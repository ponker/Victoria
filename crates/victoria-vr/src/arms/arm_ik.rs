//! First-person, render-only two-bone controller IK.
//! Quaternion helpers adapted from niansi12580/kestrel-next (GPL-3.0-or-later),
//! 021b70bb2b77b07370dcdbe8bb6bfc3242b89d3b, crates/kn-hle/src/arms.rs.
//! Palette layout, actor identification and hand axes follow the same project.
//! Calculate a complete change set before touching any model-space transforms.
use super::vr::{self, GripSample};
use std::sync::{
    Mutex,
    atomic::{
        AtomicUsize,
        Ordering::{Acquire, Relaxed, Release},
    },
    OnceLock,
};
use std::time::{Duration, Instant};

#[path = "gunplay.rs"]
pub mod gunplay;
#[path = "body.rs"]
mod body;

type Matrix = [[f32; 4]; 4];
type Bone = [f32; 12];
const PLAYER_SLOT: usize = 0x0ab5_6e38;
static BASE: AtomicUsize = AtomicUsize::new(0);
static INSTANCE: AtomicUsize = AtomicUsize::new(0);
static ACTOR: Mutex<Option<Frame>> = Mutex::new(None);
static DATA: AtomicUsize = AtomicUsize::new(0);
static SKELETON: AtomicUsize = AtomicUsize::new(0);
static PLAYER: AtomicUsize = AtomicUsize::new(0);

pub fn enable_for_title(base: usize) {
    BASE.store(base, Release);
}

#[derive(Clone, Copy)]
struct Target {
    wrist: V,
    rotation: Q,
}
#[derive(Clone, Copy)]
struct Frame {
    when: Instant,
    player: usize,
    instance: usize,
    body: Matrix,
    /// How much larger than its skeleton the title draws the player ([`body_size`]).
    size: f32,
    view: Matrix,
    targets: [Option<Target>; 2],
    posture: body::Posture,
}

fn xyz(row: [f32; 4]) -> V {
    [row[0], row[1], row[2]]
}
fn world(row: [f32; 4]) -> V {
    let packed = row[3].to_bits();
    [
        row[0] + 32. * (packed as i16 as f32),
        row[1] + 32. * ((packed >> 16) as i16 as f32),
        row[2],
    ]
}
fn basis(m: Matrix) -> Option<[V; 3]> {
    let a = [xyz(m[0]), xyz(m[1]), xyz(m[2])];
    (a.iter().all(|&v| (0.94..1.06).contains(&length(v))) && dot(cross(a[0], a[1]), a[2]) > 0.90)
        .then_some(a)
}
fn convert(camera: Matrix, player: Matrix, grip: GripSample) -> Option<Target> {
    let [r, f, u] = basis(camera)?;
    let axes = basis(player)?;
    let origin = sub(world(camera[3]), world(player[3]));
    // In true first-person the camera sits over the player's body (small horizontal XY offset),
    // whereas automatic third-person cameras (takedowns, finishers, climbs, cover) pull back
    // 1.2–3.5 m horizontally even when total 3D distance is still < 2.75 m.
    if !(0.0..2.75).contains(&length(origin)) || origin[0].hypot(origin[1]) > 0.85 {
        return None;
    }
    let local = |v: V| axes.map(|axis| dot(axis, v));
    let game = |v: V| add(scale(r, v[0]), sub(scale(u, v[1]), scale(f, v[2])));
    let ahead = unit(local(game(grip.forward)))?;
    let right = unit(cross(ahead, local(game(grip.up))))?;
    let up = cross(right, ahead);
    let rotation = qfrom_columns(ahead, up, right);
    let wrist = sub(local(add(origin, game(grip.offset))), scale(ahead, 0.07));
    (length(wrist) < 3.).then_some(Target { wrist, rotation })
}

// Copy only simple numeric types from our own mapped title. A stale player
// during a scene transition should skip this frame, not fault the camera.
fn read<T: Copy + Default>(at: usize) -> Option<T> {
    use windows_sys::Win32::System::{
        Diagnostics::Debug::ReadProcessMemory, Threading::GetCurrentProcess,
    };
    if at < 65536 {
        return None;
    }
    let mut result = T::default();
    let mut n = 0;
    let ok = unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            at as _,
            (&mut result as *mut T).cast(),
            size_of::<T>(),
            &mut n,
        )
    };
    (ok != 0 && n == size_of::<T>()).then_some(result)
}
/// The title draws a character larger or smaller than its skeleton, by a factor of its model and
/// from the body's origin: 1.027 for one lead, 2 cm at an outstretched hand. The skeleton is
/// posed for that, or the hands stand past the controllers.
/// `VICKI_VR_BODY_SIZE=0`: 1, as without this.
fn body_size(player: usize) -> f32 {
    if !body_size_on() {
        return 1.0;
    }
    let model = player.checked_add(0x20).and_then(read::<usize>).filter(|&m| m >= 65536);
    let size = model.and_then(|m| read::<f32>(m.checked_add(0x1cc)?)).filter(|s| (0.8..1.25).contains(s)).unwrap_or(1.0);
    static LAST: AtomicUsize = AtomicUsize::new(0);
    if LAST.swap(size.to_bits() as usize, Relaxed) != size.to_bits() as usize {
        vr::log_msg(&format!("vr: IK player drawn at {size:.4} of its skeleton"));
    }
    size
}
fn body_size_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("VICKI_VR_BODY_SIZE").as_deref() != Ok("0"))
}
/// Where a right-hand weapon sits in the hand, from the wrist (+X ahead, +Y up, +Z right). Judged by
/// eye, the second on a hand drawn 2 cm past the controller: both look the same in the hand.
fn palm_socket() -> V {
    if body_size_on() { [0.081, 0.053, -0.020] } else { [0.100, 0.062, -0.020] }
}
/// Straight ahead in the view (right, forward, up): how knives, bottles and grenades are aimed.
/// Along the thing itself, as with a barrel, the title would throw it at the sky or the feet.
const AHEAD: V = [0.0, 1.0, 0.0];

/// `moved` is how far the headset took the camera from the title's own place.
fn capture(base: usize, cam: Matrix, moved: V) -> Option<Frame> {
    let hands = vr::grip_samples()?;
    let player = read::<usize>(base.checked_add(PLAYER_SLOT)?)?;
    let instance = read::<usize>(player.checked_add(0x28)?)?;
    if instance < 65536 || player < 65536 {
        return None;
    }
    let body = read::<Matrix>(player.checked_add(0x40)?)?;
    let mut targets = hands.map(|h| h.and_then(|g| convert(cam, body, g)));
    let stance = basis(body).map(|axes| Stance { axes });
    let carried = (*HOLD.lock().unwrap_or_else(|e| e.into_inner())).filter(|c| c.still(player));
    let axes = basis(body);
    let head = axes.map(|axes| axes.map(|a| dot(a, sub(world(cam[3]), world(body[3])))));
    let down = axes.map_or([0.0, 0.0, -1.0], |axes| axes.map(|a| -a[2]));
    let busy = gunplay::step(player, &mut targets, carried.as_ref(), head, down);
    let supported = apply_two_hand(&mut targets, carried.filter(|c| !busy && gunplay::is_gun(c.handle)).map(|c| {
        let back = scale(qrot(c.hold.turn, [1.0, 0.0, 0.0]), gunplay::pumped());
        Hold { support: sub(c.hold.support, back), ..c.hold }
    }), stance);
    gunplay::hold_pose(carried.as_ref(), supported, vr::controller_state().right_trigger);
    vr::set_melee_in_hand(carried.is_some_and(|c| gunplay::is_melee(c.handle)));
    if let Some(c) = &carried {
        gunplay::recoil(&mut targets, c.hold.turn, supported);
    }
    gunplay::note_muzzle(player, carried.as_ref(), targets[1], body, cam);
    // The aim follows the weapon in the hand also while the title does not draw it.
    if let Some((c, right)) = carried.zip(targets[1]).filter(|(c, _)| c.drawn.elapsed() > Duration::from_millis(60)) {
        let muzzle = qrot(right.rotation, qrot(c.hold.turn, [1.0, 0.0, 0.0]));
        if let Some((axes, view)) = basis(body).zip(basis(cam)) {
            let v = add(add(scale(axes[0], muzzle[0]), scale(axes[1], muzzle[1])), scale(axes[2], muzzle[2]));
            let axis = if gunplay::is_gun(c.handle) { view.map(|a| dot(a, v)) } else { AHEAD };
            vr::set_visual_attachment(Some(axis));
            static KEPT: AtomicUsize = AtomicUsize::new(0);
            let n = KEPT.fetch_add(1, Relaxed);
            if n < 20 || n % 200 == 0 {
                vr::log_msg(&format!("vr: aim kept on the weapon while it is not drawn ({n}) ms={}", c.drawn.elapsed().as_millis()));
            }
        }
    }
    let to_body = |v: V| axes.map(|axes| axes.map(|a| dot(a, v)));
    let posture = body::posture(to_body(moved)?, to_body(xyz(cam[1]))?, to_body(xyz(cam[2]))?, carried.is_some());
    targets.iter().any(Option::is_some).then_some(Frame {
        player,
        instance,
        body,
        size: body_size(player),
        view: cam,
        targets,
        posture,
        when: Instant::now(),
    })
}
pub fn camera(cam: Matrix, moved: V) {
    let base = BASE.load(Acquire);
    if base == 0 {
        return;
    }
    if !vr::larp_arms() && INSTANCE.load(Relaxed) == 0 {
        return;
    }
    let frame = if vr::larp_arms()
        && vr::first_person_on()
        && !vr::in_vehicle()
        && !vr::cinematic_camera_active()
        && !vr::look_locked()
    {
        capture(base, cam, moved)
    } else {
        None
    };
    static SAMPLES: AtomicUsize = AtomicUsize::new(0);
    if vr::larp_arms() && SAMPLES.fetch_add(1, Relaxed) % 180 == 0 {
        vr::log_msg(&format!(
            "vr: IK camera first_person={} on_foot={} tracking={} targets={:?} matched={} rendered={}",
            vr::first_person_on(),
            !vr::in_vehicle(),
            vr::grip_samples().is_some(),
            frame.map(|f| f.targets.map(|t| t.is_some())),
            SKELETON.load(Relaxed) != 0,
            COUNT.load(Relaxed)
        ));
    }
    static LOST: AtomicUsize = AtomicUsize::new(0);
    static HAD: AtomicUsize = AtomicUsize::new(0);
    if HAD.swap(usize::from(frame.is_some()), Relaxed) == 1 && frame.is_none() && LOST.fetch_add(1, Relaxed) < 60 {
        vr::log_msg(&format!(
            "vr: IK lost its frame arms={} first_person={} vehicle={} cinematic={} look_locked={} grips={}",
            vr::larp_arms(), vr::first_person_on(), vr::in_vehicle(),
            vr::cinematic_camera_active(), vr::look_locked(), vr::grip_samples().is_some(),
        ));
    }
    publish(frame);
}

fn publish(frame: Option<Frame>) {
    let player = frame.map_or(0, |x| x.player);
    let instance = frame.map_or(0, |x| x.instance);
    let mut current = ACTOR.lock().unwrap_or_else(|e| e.into_inner());
    if player != PLAYER.load(Relaxed) || instance != INSTANCE.load(Relaxed) {
        *WRISTS.lock().unwrap_or_else(|e| e.into_inner()) = [None, None];
        vr::set_visual_attachment(None);
        *BINDINGS.lock().unwrap_or_else(|e| e.into_inner()) = [None, None];
        *SOCKETS.lock().unwrap_or_else(|e| e.into_inner()) = [None, None];
        SKELETON.store(0, Release);
        DATA.store(0, Release);
    }
    *current = frame;
    PLAYER.store(player, Release);
    INSTANCE.store(instance, Release);
}
type V = [f32; 3];
type Q = [f32; 4];

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn length(a: V) -> f32 {
    dot(a, a).sqrt()
}
fn unit(a: V) -> Option<V> {
    let n = length(a);
    (n > 1e-6 && n.is_finite()).then(|| scale(a, 1.0 / n))
}

/// Hamilton product `a b` (`b` first, then `a`).
fn qmul(a: Q, b: Q) -> Q {
    let [ax, ay, az, aw] = a;
    let [bx, by, bz, bw] = b;
    [
        aw * bx + ax * bw + ay * bz - az * by,
        aw * by - ax * bz + ay * bw + az * bx,
        aw * bz + ax * by - ay * bx + az * bw,
        aw * bw - ax * bx - ay * by - az * bz,
    ]
}
fn qrot(q: Q, v: V) -> V {
    let u = [q[0], q[1], q[2]];
    let t = scale(cross(u, v), 2.0);
    add(add(v, scale(t, q[3])), cross(u, t))
}
fn qnorm(q: Q) -> Q {
    let n = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2] + q[3] * q[3])
        .sqrt()
        .max(1e-9);
    q.map(|c| c / n)
}
/// The least turn taking direction `a` to `b`.
fn qbetween(a: V, b: V) -> Option<Q> {
    let (a, b) = (unit(a)?, unit(b)?);
    let c = cross(a, b);
    let w = 1.0 + dot(a, b);
    if w < 1e-5 {
        // Opposite: half a turn about any axis across.
        let axis = unit(cross(a, [1.0, 0.0, 0.0])).or_else(|| unit(cross(a, [0.0, 1.0, 0.0])))?;
        return Some([axis[0], axis[1], axis[2], 0.0]);
    }
    Some(qnorm([c[0], c[1], c[2], w]))
}
/// The turn whose matrix has columns `x y z` (orthonormal).
fn qfrom_columns(x: V, y: V, z: V) -> Q {
    let (m00, m11, m22) = (x[0], y[1], z[2]);
    let trace = m00 + m11 + m22;
    let q = if trace > 0.0 {
        let s = (trace + 1.0).sqrt() * 2.0;
        [
            (y[2] - z[1]) / s,
            (z[0] - x[2]) / s,
            (x[1] - y[0]) / s,
            0.25 * s,
        ]
    } else if m00 > m11 && m00 > m22 {
        let s = (1.0 + m00 - m11 - m22).sqrt() * 2.0;
        [
            0.25 * s,
            (y[0] + x[1]) / s,
            (z[0] + x[2]) / s,
            (y[2] - z[1]) / s,
        ]
    } else if m11 > m22 {
        let s = (1.0 + m11 - m00 - m22).sqrt() * 2.0;
        [
            (y[0] + x[1]) / s,
            0.25 * s,
            (z[1] + y[2]) / s,
            (z[0] - x[2]) / s,
        ]
    } else {
        let s = (1.0 + m22 - m00 - m11).sqrt() * 2.0;
        [
            (z[0] + x[2]) / s,
            (z[1] + y[2]) / s,
            0.25 * s,
            (x[1] - y[0]) / s,
        ]
    };
    qnorm(q)
}
fn conj(q: Q) -> Q {
    [-q[0], -q[1], -q[2], q[3]]
}

#[derive(Default)]
struct TwoHandState {
    held: bool,
    blend: f32,
    stock: Stock,
    /// The hold being let go of: the hand eases back from it.
    last: Option<Hold>,
}

static TWO_HAND: Mutex<TwoHandState> = Mutex::new(TwoHandState {
    held: false,
    blend: 0.0,
    stock: Stock { amount: 0.0, aim: None },
    last: None,
});

/// The actor's axes, for [`Stock`].
#[derive(Clone, Copy)]
struct Stance {
    axes: [V; 3],
}

/// LarpCity VR virtual stock (F10). While both hands hold the weapon its direction goes
/// through a speed-adaptive low pass (the One Euro filter of Casiez et al.): hand tremor is
/// damped while a deliberate turn passes nearly unchanged. The filter runs in the title's
/// world frame, so the actor turning under the weapon adds nothing to it.
#[derive(Default)]
struct Stock {
    /// 0 to 1, eased so that taking hold never jumps.
    amount: f32,
    aim: Option<Aim>,
}
#[derive(Clone, Copy)]
struct Aim {
    dir: V,
    /// Low-passed turn rate, rad/s.
    rate: f32,
    raw: V,
    when: Instant,
}

impl Stock {
    /// `dir` is a direction fixed to the weapon, in the actor's frame.
    fn steady(&mut self, level: u32, dir: V, stance: Option<&Stance>, now: Instant) -> V {
        let Some((s, min_hz)) = stance.zip([2.0, 1.0, 0.45].get((level as usize).wrapping_sub(1))) else {
            *self = Self::default();
            return dir;
        };
        let to_world = |v: V| add(add(scale(s.axes[0], v[0]), scale(s.axes[1], v[1])), scale(s.axes[2], v[2]));
        let raw = to_world(dir);
        let previous = self.aim.filter(|a| now.saturating_duration_since(a.when) < Duration::from_millis(250));
        let Some(a) = previous else {
            self.amount = 0.0;
            self.aim = Some(Aim { dir: raw, rate: 0.0, raw, when: now });
            return dir;
        };
        let dt = now.saturating_duration_since(a.when).as_secs_f32();
        if dt <= 0.0 {
            return self.mixed(dir, a.dir, s);
        }
        self.amount = (self.amount + dt / 0.2).min(1.0);
        let pass = |hz: f32| 1.0 - (-std::f32::consts::TAU * hz * dt).exp();
        let turned = dot(a.raw, raw).clamp(-1.0, 1.0).acos() / dt;
        let rate = a.rate + (turned - a.rate) * pass(1.0);
        let out = unit(add(a.dir, scale(sub(raw, a.dir), pass(min_hz + 5.0 * rate)))).unwrap_or(raw);
        self.aim = Some(Aim { dir: out, rate, raw, when: now });
        self.mixed(dir, out, s)
    }

    fn mixed(&self, dir: V, filtered: V, s: &Stance) -> V {
        let f = s.axes.map(|a| dot(a, filtered));
        unit(add(scale(dir, 1.0 - self.amount), scale(f, self.amount))).unwrap_or(dir)
    }
}

/// The weapon in the right hand as the left one finds it, in the right wrist's frame (+X
/// ahead, +Y up, +Z right). It does not depend on where the hands are.
#[derive(Clone, Copy, Debug)]
struct Hold {
    /// Turns the weapon's axes (+X muzzle, +Y left, +Z up) into the wrist's.
    turn: Q,
    /// The weapon's own origin.
    origin: V,
    /// The middle of the right hand's grip.
    grip: V,
    /// Where the left hand belongs.
    support: V,
    /// The support hand's calibration from F10.
    adjust: [i16; 6],
}
/// The weapon last drawn in the right hand, and where the title says it is carried.
#[derive(Clone, Copy)]
struct Carried {
    hold: Hold,
    drawn: Instant,
    entity: usize,
    handle: u32,
    record: usize,
    bones: u32,
}
static HOLD: Mutex<Option<Carried>> = Mutex::new(None);

impl Carried {
    /// Whether the weapon is still in the hand. The title can go without drawing it, for one
    /// when it is aimed far from the view; its attachment record then still tells.
    fn still(&self, player: usize) -> bool {
        let age = self.drawn.elapsed();
        age < Duration::from_millis(300)
            || age < Duration::from_secs(10)
                && read::<u32>(self.entity + 0x9c) == Some(self.handle)
                && attached_to(self.record, player)
                && read::<u32>(self.record + 0x148) == Some(self.bones)
    }
}

/// How the left hand takes the weapon.
#[derive(Clone, Copy)]
struct Take {
    trigger: f32,
    /// Near the weapon is enough, without the trigger.
    automatic: bool,
}

/// The left hand's palm in its wrist's frame. The palm faces +Z on that hand.
const LEFT_PALM: V = [0.080, 0.0, 0.030];
/// How far above the weapon's own point the left hand sits: below it, as seen in the headset.
const SUPPORT_RAISE: f32 = -0.030;
/// From this distance between grip and support on, the left hand steers the weapon.
const STEER_FROM: f32 = 0.09;

fn turn_about(axis: V, deg: f32) -> Q {
    let (s, c) = (deg.to_radians() * 0.5).sin_cos();
    [axis[0] * s, axis[1] * s, axis[2] * s, c]
}

/// From `a` to `b` by `t`, the short way.
fn qblend(a: Q, b: Q, t: f32) -> Q {
    let sign = if a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>() < 0.0 { -1.0 } else { 1.0 };
    qnorm(std::array::from_fn(|i| a[i] * (1.0 - t) + b[i] * sign * t))
}

/// Distance of `p` from the segment `a`-`b`.
fn off_segment(p: V, a: V, b: V) -> f32 {
    let ab = sub(b, a);
    let t = (dot(sub(p, a), ab) / dot(ab, ab).max(1e-9)).clamp(0.0, 1.0);
    length(sub(p, add(a, scale(ab, t))))
}

/// Two-handed hold. With the left hand at the weapon and its trigger held, the hand locks to
/// the weapon's own support point. A long weapon then turns about the right wrist until its
/// line through that point passes through the real left palm, keeping the right hand's roll;
/// a pistol keeps the right hand's aim. The left hand's pose on the weapon and the grab and
/// release limits follow dariulone/VI-vr-port (GPL-3.0-or-later), crates/vr-runtime/src/two_hand.rs.
fn apply_two_hand_with(
    state: &mut TwoHandState,
    targets: &mut [Option<Target>; 2],
    hold: Option<Hold>,
    take: Take,
    stock: Option<(u32, Stance, Instant)>,
) -> bool {
    let (Some(left), Some(right)) = (targets[0], targets[1]) else {
        *state = TwoHandState::default();
        return false;
    };
    let at = |v: V| add(right.wrist, qrot(right.rotation, v));
    let palm = add(left.wrist, qrot(left.rotation, LEFT_PALM));
    let mut turn = None;
    let mut keep = false;
    if let Some(h) = hold {
        let ahead = qrot(right.rotation, qrot(h.turn, [1.0, 0.0, 0.0]));
        let (grip, support) = (at(h.grip), at(h.support));
        let steers = length(sub(h.support, h.grip)) >= STEER_FROM;
        let gap = if steers {
            off_segment(palm, sub(support, scale(ahead, 0.05)), add(support, scale(ahead, 0.14)))
        } else {
            length(sub(palm, grip))
        };
        let mut aim = Some((ahead, ahead));
        if steers {
            // The point of the weapon's line as far from the wrist as the palm is.
            let (a, reach) = (sub(support, right.wrist), sub(palm, right.wrist));
            let m = dot(a, ahead);
            let far = m * m - dot(a, a) + dot(reach, reach);
            let point = add(a, scale(ahead, -m + far.max(0.0).sqrt()));
            aim = unit(point).zip(unit(reach)).filter(|(p, q)| dot(*p, *q) > 0.34);
        }
        let (take_at, drop_at) = if take.automatic { (0.11, 0.22) } else { (0.17, 0.65) };
        let wanted = take.automatic || take.trigger >= if state.held { 0.25 } else { 0.5 };
        keep = wanted && aim.is_some() && gap <= if state.held { drop_at } else { take_at };
        if keep && !state.held {
            static TAKEN: AtomicUsize = AtomicUsize::new(0);
            if TAKEN.fetch_add(1, Relaxed) < 60 {
                let turned = aim.map_or(0.0, |(p, q)| dot(p, q).clamp(-1.0, 1.0).acos().to_degrees());
                vr::log_msg(&format!("vr: two-hand hold taken gap_mm={:.0} steers={steers} turn_deg={turned:.1} {h:.3?}", gap * 1000.0));
            }
        }
        turn = aim;
        state.last = Some(h);
    }
    state.held = keep;
    state.blend = (state.blend + if keep { 0.2 } else { -0.2 }).clamp(0.0, 1.0);
    let Some(h) = state.last.filter(|_| state.blend > 0.01) else {
        state.stock = Stock::default();
        return false;
    };
    let mut held = right.rotation;
    if let Some((from, to)) = turn {
        let mut dir = unit(add(scale(from, 1.0 - state.blend), scale(to, state.blend))).unwrap_or(from);
        match stock {
            Some((level, stance, now)) if keep => dir = state.stock.steady(level, dir, Some(&stance), now),
            _ => state.stock = Stock::default(),
        }
        if let Some(q) = qbetween(from, dir) {
            held = qnorm(qmul(q, right.rotation));
            targets[1] = Some(Target { wrist: right.wrist, rotation: held });
        }
    }
    // The left hand on the weapon: under the handguard, or round the right hand on a pistol.
    let at = |v: V| add(right.wrist, qrot(held, v));
    let axis = |v: V| qrot(held, qrot(h.turn, v));
    let (f, u, right_of) = (axis([1.0, 0.0, 0.0]), axis([0.0, 0.0, 1.0]), axis([0.0, -1.0, 0.0]));
    let along = qfrom_columns(f, u, right_of);
    let (pose, point) = if length(sub(h.support, h.grip)) >= STEER_FROM {
        (qmul(turn_about(f, -58.0), qmul(turn_about(u, -14.0), along)), at(h.support))
    } else {
        let yawed = qmul(turn_about(u, -26.0), along);
        let side = qrot(yawed, [0.0, 0.0, 1.0]);
        let point = add(at(h.grip), add(scale(right_of, -0.020), add(scale(f, 0.010), scale(u, -0.012))));
        (qmul(turn_about(side, -12.0), yawed), point)
    };
    let c = h.adjust.map(f32::from);
    let pose = qnorm(qmul(pose, calib_turn(c[3], c[4], c[5])));
    let moved = add(scale(f, c[0] * 0.001), add(scale(u, SUPPORT_RAISE + c[1] * 0.001), scale(right_of, c[2] * 0.001)));
    let wrist = sub(add(point, moved), qrot(pose, LEFT_PALM));
    targets[0] = Some(Target {
        wrist: add(scale(left.wrist, 1.0 - state.blend), scale(wrist, state.blend)),
        rotation: qblend(left.rotation, pose, state.blend),
    });
    state.held
}

fn apply_two_hand(targets: &mut [Option<Target>; 2], hold: Option<Hold>, stance: Option<Stance>) -> bool {
    let level = vr::virtual_stock();
    let stock = stance.filter(|_| level > 0).map(|s| (level, s, Instant::now()));
    let take = Take { trigger: vr::controller_state().left_trigger, automatic: vr::two_hand_grab() == 1 };
    let mut state = TWO_HAND.lock().unwrap_or_else(|e| e.into_inner());
    apply_two_hand_with(&mut state, targets, hold, take, stock)
}

#[derive(Debug)]
struct Arm {
    joints: [usize; 3],
    members: Vec<(usize, usize)>,
}
type Rig = [Arm; 2];

// Finger branches identify the two wrists even if the hands cross.
fn discover(parents: &[i16], poses: &[Bone], map: &[i16]) -> Option<Rig> {
    let n = parents.len();
    let mut children = vec![Vec::new(); n];
    for (i, &p) in parents.iter().enumerate() {
        if p >= 0 && p as usize != i {
            if let Some(kids) = children.get_mut(p as usize) {
                kids.push(i);
            }
        }
    }
    let point = |i: usize| {
        let b = *poses.get(usize::try_from(*map.get(i)?).ok()?)?;
        valid(b).then(|| position(b))
    };
    // Some player models have additional branching chains (hair, cloth)
    // or short helper bones in the arm. Require a plausible pair of limbs
    // on opposite shoulders. Never pick the first two branches by index.
    let parent_joint = |mut i: usize| -> Option<usize> {
        let end = point(i)?;
        for _ in 0..=2 {
            i = usize::try_from(*parents.get(i)?).ok()?;
            let len = length(sub(point(i)?, end));
            if len >= 0.06 {
                // A short inline twist joint is not an elbow. Let the
                // geometric search inspect its ancestors before binding.
                return (0.20..0.45).contains(&len).then_some(i);
            }
        }
        None
    };
    // Preserve the unambiguous original layout even when an outfit
    // omits model-space entries for some individual fingers.
    let mut classic = (0..n).filter(|&i| {
        children[i]
            .iter()
            .filter(|&&j| children[j].iter().any(|&k| !children[k].is_empty()))
            .count()
            >= 4
    });
    let direct = |w: usize| -> Option<[usize; 3]> {
        let e = usize::try_from(parents[w]).ok()?;
        let s = usize::try_from(*parents.get(e)?).ok()?;
        (parent_joint(w)? == e && parent_joint(e)? == s).then_some([s, e, w])
    };
    let original = match (classic.next(), classic.next(), classic.next()) {
        (Some(a), Some(b), None) => direct(a).zip(direct(b)),
        _ => None,
    };
    let mut limbs = [None; 2];
    if let Some((a, b)) = original {
        limbs = [Some(a), Some(b)];
    } else {
        // Additional multi-branch roots (hair, cloth, face) can look
        // like palms. Rank by compact articulated digits and limb geometry
        // instead of failing the whole player on the first extra root.
        let mut best = [f32::NEG_INFINITY; 2];
        let mut runner = best;
        let mut branches = 0;
        for palm in 0..n {
            if children[palm].len() < 3 {
                continue;
            }
            let articulated = children[palm]
                .iter()
                .filter(|&&j| !children[j].is_empty())
                .count();
            if articulated < 3 {
                continue;
            }
            branches += 1;
            // A palm helper may sit below the wrist. Allow unmapped helpers
            // and split twist bones, but only move a mapped, valid chain.
            let mut wrist = palm;
            for _ in 0..=2 {
                let w = wrist;
                let Some(parent) = usize::try_from(parents[w])
                    .ok()
                    .filter(|&i| i < n && i != w)
                else {
                    break;
                };
                wrist = parent;
                let Some(hand) = point(w) else { continue };
                if point(palm).is_some_and(|p| length(sub(p, hand)) > 0.135) {
                    break;
                }
                let digits = children[palm]
                    .iter()
                    .filter(|&&j| {
                        !children[j].is_empty()
                            && std::iter::once(&j)
                                .chain(children[j].iter())
                                .filter_map(|&i| point(i))
                                .any(|p| (0.004..0.19).contains(&length(sub(p, hand))))
                    })
                    .count();
                if digits < 3 {
                    continue;
                }
                let mut joints = [0; 7];
                let mut count = 0;
                let mut i = parent;
                for _ in 0..10 {
                    if i >= n || i == w || joints[..count].contains(&i) {
                        break;
                    }
                    if point(i).is_some() {
                        joints[count] = i;
                        count += 1;
                        if count == joints.len() {
                            break;
                        }
                    }
                    let Ok(next) = usize::try_from(parents[i]) else {
                        break;
                    };
                    i = next;
                }
                let mut candidate = None;
                for (k, &e) in joints[..count].iter().enumerate() {
                    let elbow = point(e)?;
                    let fore = length(sub(hand, elbow));
                    if !(0.13..0.45).contains(&fore) {
                        continue;
                    }
                    // An inline helper stays on its segment. Never skip the
                    // actual bend to treat a twist bone as the elbow.
                    if joints[..k]
                        .iter()
                        .any(|&i| point(i).is_some_and(|p| distance(p, hand, elbow) > 0.045))
                    {
                        continue;
                    }
                    for j in k + 1..count {
                        let s = joints[j];
                        let sh = point(s)?;
                        if joints[k + 1..j]
                            .iter()
                            .any(|&i| point(i).is_some_and(|p| distance(p, elbow, sh) > 0.045))
                        {
                            continue;
                        }
                        let upper = length(sub(sh, elbow));
                        if !(0.13..0.46).contains(&upper) || !(0.055..0.42).contains(&sh[0].abs()) {
                            continue;
                        }
                        let score = digits.min(5) as f32 * 2.0
                            - (fore - 0.255).abs() * 12.
                            - (upper - 0.29).abs() * 12.
                            - (sh[0].abs() - 0.18).abs() * 8.
                            - if w == palm { 0. } else { 0.65 };
                        if candidate.is_none_or(|(v, _, _)| score > v) {
                            candidate = Some((score, usize::from(sh[0] > 0.), [s, e, w]));
                        }
                    }
                }
                if let Some((score, side, chain)) = candidate {
                    if score > best[side] {
                        if limbs[side] != Some(chain) {
                            runner[side] = best[side];
                        }
                        best[side] = score;
                        limbs[side] = Some(chain);
                    } else if limbs[side] != Some(chain) {
                        runner[side] = runner[side].max(score);
                    }
                }
            }
        }
        if (0..2).any(|i| best[i] < 2.5 || best[i] - runner[i] < 0.05) {
            static FAILED: AtomicUsize = AtomicUsize::new(0);
            if FAILED.fetch_add(1, Relaxed) % 600 == 0 {
                vr::log_msg(&format!(
                    "vr: IK branch groups={branches} candidates={limbs:?} scores={best:?} alternatives={runner:?}"
                ));
            }
            return None;
        }
    }
    let mut visited = vec![false; n];
    let mut chain = |[s, e, w]: [usize; 3]| -> Option<Arm> {
        let mut pending = vec![(s, 0)];
        let mut members = Vec::new();
        while let Some((i, part)) = pending.pop() {
            if *visited.get(i)? {
                return None;
            }
            visited[i] = true;
            let part = if i == w {
                2
            } else if i == e {
                1
            } else {
                part
            };
            members.push((i, part));
            pending.extend(children[i].iter().map(|&child| (child, part)));
        }
        Some(Arm {
            joints: [s, e, w],
            members,
        })
    };
    Some([chain(limbs[0]?)?, chain(limbs[1]?)?])
}

fn position(b: Bone) -> V {
    [b[4], b[5], b[6]]
}
fn orientation(b: Bone) -> Q {
    [b[0], b[1], b[2], b[3]]
}
fn valid(b: Bone) -> bool {
    b[..7].iter().all(|x| x.is_finite())
        && length(position(b)) < 8.
        && (0.8..1.2).contains(&b[..4].iter().map(|v| v * v).sum::<f32>())
}
fn distance(p: V, a: V, b: V) -> f32 {
    let v = sub(b, a);
    length(sub(
        sub(p, a),
        scale(v, (dot(sub(p, a), v) / dot(v, v).max(1e-6)).clamp(0., 1.)),
    ))
}

/// `right`: whose arm it is. With the torso turned its shoulder can be past the body's middle.
fn solve([s, e, w]: [V; 3], goal: V, right: bool) -> Option<[V; 3]> {
    let a = length(sub(e, s));
    let b = length(sub(w, e));
    if ![a, b].iter().all(|x| (0.05..0.65).contains(x)) {
        return None;
    }
    let dir = unit(sub(goal, s))?;
    let reach = length(sub(goal, s));
    // Small shoulder excursion at full extension, never stretch a limb.
    // Let the shoulder retreat slightly when the animation pushes it
    // into the tracked wrist, keeping a minimum comfortable bend radius.
    let extension = (reach - a - b + 0.001).clamp(0., 0.12);
    let retreat = (0.42 * (a + b) - reach).clamp(0., 0.09);
    let shoulder = add(s, scale(dir, extension - retreat));
    let d = length(sub(goal, shoulder)).clamp((a - b).abs() + 0.001, a + b - 0.001);
    let pole = |v: V| unit(sub(v, scale(dir, dot(v, dir))));
    // A straight or folded animation has an unstable elbow plane.
    // Bias toward the actor's outside and down, independently of that clip.
    let side = if right { 1. } else { -1. };
    let bend = pole([side * 0.62, -0.24, -1.]).or_else(|| pole([side, 0., 0.]))?;
    let along = (a * a + d * d - b * b) / (2. * d);
    let height = (a * a - along * along).max(0.).sqrt();
    Some([
        shoulder,
        add(shoulder, add(scale(dir, along), scale(bend, height))),
        add(shoulder, scale(dir, d)),
    ])
}

// Bone poses are in model space, so these are absolute segment turns,
// not parent-relative rotations. Keep the exact tracked hand transform.
fn share_roll(turns: &mut [Q; 3], [s, e, w]: [V; 3]) -> Option<()> {
    let lower = unit(sub(w, e))?;
    let upper = unit(sub(e, s))?;
    // Remove the forearm's reach swing, then project the remaining
    // quaternion onto its long axis. Pure wrist flexion has no twist.
    let [x, y, z, real] = qmul(turns[2], conj(turns[1]));
    let axial = dot([x, y, z], lower);
    let norm = axial * axial + real * real;
    // Smoothly limit extreme rolls. This periodic response is identical
    // for q and -q and has no discontinuity at a half turn.
    let sin = 2. * axial * real / norm.max(0.05);
    let cos = (real * real - axial * axial) / norm.max(0.05);
    let roll = sin * (1.20 - 0.40 * cos);
    for (i, axis, weight) in [(0, upper, 0.30), (1, lower, 1.0)] {
        let (sn, cs) = (0.5 * weight * roll).sin_cos();
        let [a, b, c] = scale(axis, sn);
        turns[i] = qnorm(qmul([a, b, c, cs], turns[i]));
    }
    Some(())
}

fn plan(
    rig: &Rig,
    poses: &[Bone],
    map: &[i16],
    targets: [Option<Target>; 2],
    wrists: &mut [Option<Wrist>; 2],
) -> Option<Vec<(usize, Bone)>> {
    plan_with_fists(rig, &[], poses, map, targets, [0.0, 0.0], None, None, &mut Watch::default(), wrists)
}

/// A bone of the clothes, moved with the nearest part of the torso (where it was, where it is, its
/// turn). Left where the title has it, it tears the shirt when the body squats.
fn worn(torso: &[(V, V, Q)], mut bone: Bone) -> Option<Bone> {
    let at = Some(bone).filter(|b| valid(*b)).map(position)?;
    let far = |part: &(V, V, Q)| length(sub(at, part.0));
    let near = torso.iter().min_by(|a, b| far(a).total_cmp(&far(b)))?;
    let &(from, to, turn) = Some(near).filter(|part| far(part) < 0.35)?;
    let turned = qnorm(qmul(turn, orientation(bone)));
    bone[..4].copy_from_slice(&turned);
    bone[4..7].copy_from_slice(&add(to, qrot(turn, sub(at, from))));
    Some(bone).filter(|b| valid(*b))
}

fn plan_with_fists(
    rig: &Rig,
    parents: &[i16],
    poses: &[Bone],
    map: &[i16],
    targets: [Option<Target>; 2],
    fists: [f32; 2],
    body: Option<&body::Map>,
    posed: Option<&body::Posed>,
    watch: &mut Watch,
    wrists: &mut [Option<Wrist>; 2],
) -> Option<Vec<(usize, Bone)>> {
    let index = |i: usize| {
        usize::try_from(*map.get(i)?)
            .ok()
            .filter(|&v| v < poses.len())
    };
    let posed = body.zip(posed);
    let mut changes = Vec::new();
    let mut seen = vec![false; poses.len()];
    let mut sides = [false; 2];
    let mut elbows = [None; 2];
    for arm in rig {
        let [s, e, w] = arm.joints;
        let joints = [poses[index(s)?], poses[index(e)?], poses[index(w)?]];
        if !joints.iter().copied().all(valid) {
            return None;
        }
        let old = joints.map(position);
        // LarpCity VR: by name; or against the other shoulder, for with the torso turned both
        // can be on one side of the body's middle.
        let side = posed.and_then(|(m, _)| m.side_of(s)).unwrap_or_else(|| {
            let across = |arm: &Arm| index(arm.joints[0]).map(|i| poses[i][4]);
            let other = rig.iter().find(|a| a.joints[0] != s).and_then(across);
            usize::from(old[0][0] > other.unwrap_or(0.0))
        });
        if sides[side] {
            return None;
        }
        sides[side] = true;
        let Some(goal) = targets[side] else { continue };
        let new = match posed.and_then(|(_, p)| p.joints[side]) {
            Some(joints) => joints,
            None => solve(old, goal.wrist, side == 1)?,
        };
        let mut turns = [
            qbetween(sub(old[1], old[0]), sub(new[1], new[0]))?,
            qbetween(sub(old[2], old[1]), sub(new[2], new[1]))?,
            qmul(goal.rotation, conj(qnorm(orientation(joints[2])))),
        ];
        share_roll(&mut turns, new)?;
        elbows[side] = Some(new[1]);
        let mut wrist = Wrist {
            chain: old,
            from: old[2],
            to: new[2],
            goal: goal.wrist,
            rotation: goal.rotation,
            delta: turns[2],
            bones: [0; 64],
            worn: [0; 64],
        };
        let fist_curl = fists[side].clamp(0.0, 1.0);
        // Hand local `up` axis in model space; right-hand rule curls fingers inward toward the
        // palm (`+up` for right hand -> `-right`, `-up` for left hand -> `+right`).
        let up_axis = qrot(goal.rotation, [0.0, 1.0, 0.0]);
        let curl_axis = if fist_curl > 0.01 && !parents.is_empty() {
            let sign = if side == 1 { 1.0f32 } else { -1.0f32 };
            Some(scale(up_axis, sign))
        } else {
            None
        };
        // Identify the thumb branch so only the 4 fingers curl into a fist (thumb stays natural).
        // The thumb's digit root sits highest along the hand's `+up` axis among the digit roots.
        let mut is_thumb = if curl_axis.is_some() { vec![false; parents.len()] } else { Vec::new() };
        if curl_axis.is_some() {
            let mut depth_map = vec![u8::MAX; parents.len()];
            let mut has_child = vec![false; parents.len()];
            if w < depth_map.len() {
                depth_map[w] = 0;
            }
            for &(i, part) in &arm.members {
                if part == 2 && i != w && i < depth_map.len() {
                    if let Ok(pi) = usize::try_from(*parents.get(i).unwrap_or(&-1)) {
                        if pi < depth_map.len() && depth_map[pi] != u8::MAX {
                            depth_map[i] = depth_map[pi].saturating_add(1);
                            has_child[pi] = true;
                        }
                    }
                }
            }
            let d1_digits: Vec<usize> = arm
                .members
                .iter()
                .filter_map(|&(i, part)| (part == 2 && i < depth_map.len() && depth_map[i] == 1 && has_child[i]).then_some(i))
                .collect();
            let root_depth = if d1_digits.len() >= 3 { 1 } else { 2 };
            let thumb_root = arm
                .members
                .iter()
                .filter_map(|&(i, part)| {
                    if part != 2 || i >= depth_map.len() || depth_map[i] != root_depth || !has_child[i] {
                        return None;
                    }
                    let idx = index(i)?;
                    let p = position(poses[idx]);
                    let world_p = add(new[2], qrot(turns[2], sub(p, old[2])));
                    let score = dot(sub(world_p, new[2]), up_axis);
                    Some((i, score))
                })
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|(i, _)| i);
            if let Some(tr) = thumb_root {
                is_thumb[tr] = true;
                for &(i, part) in &arm.members {
                    if part == 2 && i < is_thumb.len() {
                        if let Ok(pi) = usize::try_from(*parents.get(i).unwrap_or(&-1)) {
                            if pi < is_thumb.len() && is_thumb[pi] {
                                is_thumb[i] = true;
                            }
                        }
                    }
                }
            }
        }
        // Hierarchical finger state indexed by skeleton bone index (only allocated when curling).
        let mut finger_state: Vec<Option<(u8, V, V, Q)>> = if curl_axis.is_some() {
            vec![None; parents.len()]
        } else {
            Vec::new()
        };
        for &(i, mut part) in &arm.members {
            if part == 2 && i < 4096 {
                wrist.bones[i / 64] |= 1u64 << (i % 64);
            }
            let Some(idx) = index(i) else { continue };
            if seen[idx] {
                return None;
            }
            seen[idx] = true;
            let mut bone = poses[idx];
            if !valid(bone) {
                return None;
            }
            if let Some((q, at)) = posed.filter(|_| part < 2).and_then(|(_, p)| p.bones.get(i).copied().flatten()) {
                bone[..4].copy_from_slice(&q);
                bone[4..7].copy_from_slice(&at);
                if !valid(bone) {
                    return None;
                }
                changes.push((idx, bone));
                continue;
            }
            let p = position(bone);
            if part < 2 && i != s && i != e {
                part = usize::from(distance(p, old[1], old[2]) < distance(p, old[0], old[1]));
            }
            let mut rot = qnorm(qmul(turns[part], orientation(bone)));
            let mut pos = add(new[part], qrot(turns[part], sub(p, old[part])));
            if let Some(axis) = curl_axis {
                if part == 2 && i < finger_state.len() {
                    if i == w {
                        finger_state[i] = Some((0, pos, pos, [0.0, 0.0, 0.0, 1.0]));
                    } else if !is_thumb[i] {
                        let parent_idx = usize::try_from(*parents.get(i).unwrap_or(&-1)).ok();
                        if let Some((p_depth, p_base, p_curled, p_curl)) =
                            parent_idx.and_then(|pi| finger_state.get(pi).copied().flatten())
                        {
                            let depth = p_depth.saturating_add(1);
                            let base_pos = pos;
                            pos = add(p_curled, qrot(p_curl, sub(base_pos, p_base)));
                            let dist_w = length(sub(base_pos, new[2]));
                            let joint_rad = match depth {
                                1 => if dist_w > 0.065 { fist_curl * 1.10 } else { 0.0 },
                                2 => fist_curl * 1.15,
                                3 => fist_curl * 1.25,
                                _ => fist_curl * 0.90,
                            };
                            let cum_curl = if joint_rad > 0.0 {
                                let (sn, cs) = (0.5 * joint_rad).sin_cos();
                                let [ax, ay, az] = scale(axis, sn);
                                qnorm(qmul([ax, ay, az, cs], p_curl))
                            } else {
                                p_curl
                            };
                            rot = qnorm(qmul(cum_curl, rot));
                            finger_state[i] = Some((depth, base_pos, pos, cum_curl));
                        }
                    }
                }
            }
            bone[..4].copy_from_slice(&rot);
            bone[4..7].copy_from_slice(&pos);
            if !valid(bone) {
                return None;
            }
            changes.push((idx, bone));
        }
        wrists[side] = Some(wrist);
    }
    // Carry loose wrist-worn accessories (watches, straps, bracelets) that hang from
    // non-arm bones near either posed wrist (within 10 cm) along with that wrist.
    if !parents.is_empty() && wrists.iter().any(Option::is_some) {
        let mut arm_ancestor = vec![false; parents.len()];
        for arm in rig {
            let mut cur = arm.joints[0];
            for _ in 0..64 {
                if cur >= arm_ancestor.len() || arm_ancestor[cur] {
                    break;
                }
                arm_ancestor[cur] = true;
                let p = parents[cur];
                if p < 0 || p as usize == cur {
                    break;
                }
                cur = p as usize;
            }
        }
        let mut worn_side: Vec<Option<usize>> = vec![None; parents.len()];
        let live = |i: usize| Some(poses[index(i)?]).filter(|&b| valid(b));
        let seat = watch.seat(live);
        // Two passes handle child bones whose index precedes or follows their parent.
        for _ in 0..2 {
            for i in 0..parents.len() {
                if arm_ancestor[i] || worn_side[i].is_some() || body.is_some_and(|m| m.is_body(i)) {
                    continue;
                }
                let Some(idx) = index(i) else { continue };
                if seen[idx] {
                    continue;
                }
                let bone = poses[idx];
                if !valid(bone) {
                    continue;
                }
                let inherited = usize::try_from(parents[i])
                    .ok()
                    .and_then(|pi| worn_side.get(pi).copied().flatten());
                let near = || {
                    let p = position(bone);
                    let mut best: Option<(usize, f32)> = None;
                    for (side, w) in wrists.iter().enumerate() {
                        if let Some(w) = w {
                            let d = length(sub(p, w.from));
                            if d <= 0.10 && best.is_none_or(|(_, bd)| d < bd) {
                                best = Some((side, d));
                            }
                        }
                    }
                    best.map(|(s, _)| s)
                };
                let chosen = match seat.filter(|_| watch.bones.contains(&i)) {
                    Some(seat) => wrists[seat.side].is_some().then_some(seat.side),
                    None => inherited.or_else(near),
                };
                if let Some(side) = chosen {
                    worn_side[i] = Some(side);
                }
            }
        }
        watch.posed.clear();
        watch.worn = seat.and_then(|seat| {
            let root = live(*watch.bones.first()?)?;
            let (at, turn) = seat.place(wrists[seat.side].as_ref()?, elbows[seat.side]?, live(seat.skin)?, root, watch.face)?;
            // The skin under it goes with it. The rest of the forearm takes only a part of the
            // hand's roll, and a wrist is no cylinder: turned less, it comes out through the strap.
            let skin = index(seat.skin)?;
            let with = qnorm(qmul(turn, conj(qnorm(orientation(root)))));
            if let Some((_, bone)) = changes.iter_mut().find(|c| c.0 == skin) {
                let (rot, pos) = (qmul(with, orientation(poses[skin])), sub(position(poses[skin]), position(root)));
                let mut turned = *bone;
                turned[..4].copy_from_slice(&qnorm(rot));
                turned[4..7].copy_from_slice(&add(at, qrot(with, pos)));
                if valid(turned) {
                    *bone = turned;
                }
            }
            // Its case faces the way the root does, which the animations' does not quite.
            let case = live(*watch.bones.last()?)?;
            Some((seat.side, position(root), at, qnorm(qmul(qmul(turn, watch.case), conj(qnorm(orientation(case)))))))
        });
        for (i, side) in worn_side.into_iter().enumerate() {
            let Some(side) = side else { continue };
            let Some(w) = wrists[side].as_mut() else { continue };
            let (from, to, delta) = match watch.worn {
                Some((s, from, to, turn)) if s == side && watch.bones.contains(&i) => (from, to, turn),
                _ => (w.from, w.to, w.delta),
            };
            let Some(idx) = index(i) else { continue };
            if seen[idx] {
                continue;
            }
            let mut bone = poses[idx];
            if !valid(bone) {
                continue;
            }
            let p = position(bone);
            let rot = qnorm(qmul(delta, orientation(bone)));
            let pos = add(to, qrot(delta, sub(p, from)));
            bone[..4].copy_from_slice(&rot);
            bone[4..7].copy_from_slice(&pos);
            if valid(bone) {
                seen[idx] = true;
                if i < 4096 {
                    w.bones[i / 64] |= 1u64 << (i % 64);
                    w.worn[i / 64] |= 1u64 << (i % 64);
                }
                if watch.bones.contains(&i) {
                    watch.posed.push((i, bone));
                }
                changes.push((idx, bone));
            }
        }
    }
    if let Some((_, from, to, turn)) = watch.worn {
        for idx in watch.strap(poses, map) {
            let mut bone = poses[idx];
            let (rot, pos) = (qmul(turn, orientation(bone)), add(to, qrot(turn, sub(position(bone), from))));
            bone[..4].copy_from_slice(&qnorm(rot));
            bone[4..7].copy_from_slice(&pos);
            if valid(bone) && !seen[idx] {
                seen[idx] = true;
                changes.push((idx, bone));
            }
        }
    }
    // LarpCity VR: the rest of the body.
    for (i, place) in posed.iter().flat_map(|(_, p)| p.bones.iter().enumerate()) {
        let Some((q, at)) = *place else { continue };
        let Some(idx) = index(i).filter(|&idx| !seen[idx]) else { continue };
        let mut bone = poses[idx];
        bone[..4].copy_from_slice(&q);
        bone[4..7].copy_from_slice(&at);
        if valid(bone) {
            seen[idx] = true;
            changes.push((idx, bone));
        }
    }
    // The bones an outfit brings along come after the skeleton's, unnamed and not in `map`.
    if let Some((body, p)) = posed {
        let torso: Vec<_> = (0..p.moved.len())
            .filter(|&i| body.is_torso(i))
            .filter_map(|i| p.moved[i])
            .collect();
        let first = map
            .iter()
            .filter_map(|&i| usize::try_from(i).ok())
            .max()
            .map_or(0, |last| last + 1);
        for idx in first..poses.len() {
            if let Some(bone) = worn(&torso, poses[idx]).filter(|_| !seen[idx]) {
                seen[idx] = true;
                changes.push((idx, bone));
            }
        }
    }
    (!changes.is_empty()).then_some(changes)
}

fn region(at: usize, len: usize, write: bool) -> bool {
    use windows_sys::Win32::System::Memory::*;
    if at < 65536 || len == 0 {
        return false;
    }
    let mut info: MEMORY_BASIC_INFORMATION = unsafe { std::mem::zeroed() };
    if unsafe { VirtualQuery(at as _, &mut info, size_of::<MEMORY_BASIC_INFORMATION>()) } == 0
        || info.State != MEM_COMMIT
        || info.Protect & (PAGE_GUARD | PAGE_NOACCESS) != 0
    {
        return false;
    }
    if write
        && info.Protect
            & (PAGE_READWRITE | PAGE_WRITECOPY | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY)
            == 0
    {
        return false;
    }
    at.checked_add(len)
        .is_some_and(|end| end <= (info.BaseAddress as usize).saturating_add(info.RegionSize))
}

struct Cache {
    data: usize,
    parents: Vec<i16>,
    rig: Rig,
    fingers: [Option<gunplay::FingerRig>; 2],
    body: Option<body::Map>,
    watch: Watch,
}
/// The wrist watch: bones of its own under the skeleton's root, not the arm's.
#[derive(Clone, Default)]
struct Watch {
    /// Its root first, its case last. Empty without one, or with `VICKI_VR_WATCH=0` (it then turns
    /// with the hand).
    bones: Vec<usize>,
    /// The case's turn from the root at rest, and which way from it.
    case: Q,
    face: V,
    seats: [Option<Seat>; 2],
    /// The arm it is on, and its root's place before, place after and the turn of it all.
    worn: Option<(usize, V, V, Q)>,
    /// Its bones as posed for that.
    posed: Vec<(usize, Bone)>,
}
/// The skin of a wrist, which the title keeps the watch's root on. How far it is twisted against
/// the hand differs between animations, and the watch with it: here it goes as with a straight,
/// untwisted wrist.
#[derive(Clone, Copy)]
struct Seat {
    side: usize,
    skin: usize,
    /// From the elbow to the hand, and the skin's place and turn, as seen from the hand at rest.
    down: V,
    at: V,
    turn: Q,
}
impl Seat {
    fn find(names: &[String], rest: &[(Q, V)], side: usize) -> Option<Self> {
        let arm = ["l", "r"][side];
        let bone = |name: &str| names.iter().position(|n| *n == name.replace('*', arm)).filter(|&i| i < rest.len());
        let skin = bone("rb_*_wrist01")?;
        let [(_, elbow), (hand, wrist), (turn, at)] = [rest[bone("skel_*_forearm")?], rest[bone("skel_*_hand")?], rest[skin]];
        let local = |v: V| qrot(conj(hand), v);
        Some(Self { side, skin, down: local(unit(sub(wrist, elbow))?), at: local(sub(at, wrist)), turn: qnorm(qmul(conj(hand), turn)) })
    }
    /// Place and turn of the watch's root on the posed arm, from where the title has it (`root`)
    /// on the `skin` of its own. The arm posed often bends the wrist where the player's own is
    /// straight, for nothing tells where their elbow is. So the watch's `face`, seen from its
    /// root, looks the way the back of the hand does, as far as the forearm allows.
    fn place(&self, hand: &Wrist, elbow: V, skin: Bone, root: Bone, face: V) -> Option<(V, Q)> {
        let down = unit(sub(hand.to, elbow))?;
        let ahead = qrot(hand.rotation, self.down);
        let bend = qbetween(ahead, down)?;
        let straight = qnorm(qmul(bend, hand.rotation));
        let moved = qmul(qmul(straight, self.turn), conj(qnorm(orientation(skin))));
        let off = add(qrot(straight, self.at), qrot(moved, sub(position(root), position(skin))));
        let turn = qnorm(qmul(moved, orientation(root)));
        let around = |v: V| sub(v, scale(down, dot(v, down)));
        let bent = qrot(turn, face);
        // A little of the forearm's own way settles it with the hand's back along the forearm, and
        // more of it past a right angle, where the hand's back would flip to the other side.
        let own = 0.25 + 3.0 * (0.2 - dot(ahead, down)).max(0.0);
        let wanted = add(around(qrot(conj(bend), bent)), scale(around(bent), own));
        let spin = unit(around(bent)).zip(unit(wanted)).and_then(|(a, b)| qbetween(a, b)).unwrap_or([0., 0., 0., 1.]);
        Some((add(hand.to, qrot(spin, off)), qnorm(qmul(spin, turn))))
    }
}
impl Watch {
    fn find(names: &[String], rest: &[(Q, V)]) -> Self {
        static ON: OnceLock<bool> = OnceLock::new();
        let on = *ON.get_or_init(|| std::env::var("VICKI_VR_WATCH").as_deref() != Ok("0"));
        let bones: Vec<usize> = names.iter().enumerate().filter(|(_, n)| on && n.starts_with("watch_")).map(|(i, _)| i).collect();
        let ends = bones.first().zip(bones.last()).and_then(|(&root, &case)| rest.get(root).zip(rest.get(case)));
        let (case, face) = ends.map_or(([0., 0., 0., 1.], [0.; 3]), |(root, case)| {
            (qnorm(qmul(conj(root.0), case.0)), qrot(conj(root.0), sub(case.1, root.1)))
        });
        Self { bones, case, face, seats: [0, 1].map(|side| Seat::find(names, rest, side)), ..Default::default() }
    }
    /// The wrist it is on.
    fn seat(&self, live: impl Fn(usize) -> Option<Bone>) -> Option<Seat> {
        let root = position(live(*self.bones.first()?)?);
        let far = |s: &Seat| Some(length(sub(position(live(s.skin)?), root)));
        let near = self.seats.iter().flatten().filter_map(|s| Some((far(s)?, *s))).filter(|(d, _)| *d < 0.10);
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, s)| s)
    }
    /// The strap's own poses. An outfit's parts keep theirs behind the skeleton's, unnamed and
    /// not in `map`. The watch's begin with a copy of its root; the links after it are no farther
    /// from that than a wrist is thick, so clothes a hand hangs beside are never taken for them.
    fn strap(&self, poses: &[Bone], map: &[i16]) -> Vec<usize> {
        const LINKS: usize = 8;
        const RADIUS: f32 = 0.055;
        let root = self.bones.first().and_then(|&i| usize::try_from(*map.get(i)?).ok()).and_then(|i| Some(*poses.get(i)?));
        let Some(root) = root.filter(|&b| valid(b)) else { return Vec::new() };
        let from_root = |b: Bone| length(sub(position(b), position(root)));
        let copy = |b: Bone| {
            let same = orientation(b).iter().zip(orientation(root)).map(|(a, b)| a * b).sum::<f32>();
            valid(b) && from_root(b) < 0.001 && same.abs() > 0.9999
        };
        let behind = map.iter().filter_map(|&i| usize::try_from(i).ok()).max().map_or(0, |i| i + 1);
        let Some(first) = (behind..poses.len()).find(|&i| copy(poses[i])) else { return Vec::new() };
        (first..poses.len().min(first + LINKS)).filter(|&i| valid(poses[i]) && from_root(poses[i]) < RADIUS).collect()
    }
    /// The same for the body as drawn, `size` times its skeleton.
    fn drawn(mut self, size: f32) -> Self {
        for (_, bone) in &mut self.posed {
            let at = scale(position(*bone), size);
            bone[4..7].copy_from_slice(&at);
        }
        self
    }
    /// The dial, which the title attaches to `bone` of the watch, on that bone and `off` from it.
    /// Its place in `rows` is for the title's own pose of the arm. `was` is the wrist the watch
    /// was posed with, `now` that of the camera being drawn.
    fn carry(&self, bone: usize, off: V, was: &Wrist, now: &Wrist, body: Matrix, mut rows: Matrix) -> Option<Matrix> {
        let at = self.posed.iter().find(|b| b.0 == bone)?.1;
        let since = qnorm(qmul(now.rotation, conj(was.rotation)));
        let turn = qnorm(qmul(since, orientation(at)));
        let axes = basis(body)?;
        let from_model = |v: V| add(add(scale(axes[0], v[0]), scale(axes[1], v[1])), scale(axes[2], v[2]));
        let on_wrist = add(sub(position(at), was.to), qrot(qnorm(orientation(at)), off));
        let place = add(world(body[3]), from_model(add(now.to, qrot(since, on_wrist))));
        if length(sub(place, world(rows[3]))) > 1.5 {
            return None;
        }
        let sector = sub(world(rows[3]), xyz(rows[3]));
        rows[3][..3].copy_from_slice(&sub(place, sector));
        for (i, row) in rows[..3].iter_mut().enumerate() {
            let size = length(xyz(*row));
            let axis = std::array::from_fn(|k| if k == i { size } else { 0.0 });
            row[..3].copy_from_slice(&from_model(qrot(turn, axis)));
        }
        rows.iter().all(|r| r[..3].iter().all(|x| x.is_finite())).then_some(rows)
    }
}
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

/// The body posed last, for what the title attaches to it.
struct Worn {
    player: usize,
    when: Instant,
    moved: Vec<Option<(V, V, Q)>>,
}
static WORN: Mutex<Option<Worn>> = Mutex::new(None);
static BODY: Mutex<Option<body::State>> = Mutex::new(None);
static RIG: Mutex<Option<Cache>> = Mutex::new(None);
static BUSY: [Mutex<()>; 32] = [const { Mutex::new(()) }; 32];
static COUNT: AtomicUsize = AtomicUsize::new(0);

/// Owns the rollback until the original skinning function returns.
#[must_use]
pub struct Restore {
    entries: Vec<(*mut Bone, Bone)>,
    _guard: std::sync::MutexGuard<'static, ()>,
}
impl Drop for Restore {
    fn drop(&mut self) {
        for &(addr, value) in &self.entries {
            // SAFETY: same title call, same leased buffer, no retained pointer.
            unsafe {
                addr.write_unaligned(value);
            }
        }
    }
}

// SAFETY: supplied by a live palette call. No references to game data escape
// that call. Model transforms follow the local run, with a signed index map.
unsafe fn apply(s: usize, frame: Frame, bind: bool) -> Option<Restore> {
    let buffer = read::<usize>(s)?;
    let data = read::<usize>(s.checked_add(0x18)?)?;
    let bones = read::<i32>(s.checked_add(0x1d0)?)?;
    let model = read::<i32>(s.checked_add(0x1d8)?)?;
    if !(32..4096).contains(&bones) || !(bones..4096).contains(&model) || buffer % 4 != 0 {
        return None;
    }
    let guard = BUSY[(buffer >> 6) % BUSY.len()].try_lock().ok()?;
    let (n, m) = (bones as usize, model as usize);
    let parents = read::<usize>(data.checked_add(0x40)?)?;
    let first = buffer.checked_add(0x30 + m * 48)?;
    let table = first.checked_add(m * 48)?;
    if parents % 2 != 0
        || !region(parents, 2 * n, false)
        || !region(first, 48 * m, true)
        || !region(table, 2 * n, false)
    {
        return None;
    }
    // SAFETY: title owns these arrays throughout the callback. Counts, alignment
    // and committed ranges are validated. End all immutable borrows before writes.
    let mut wrists = [None, None];
    let mut posed = None;
    let mut watch;
    // From here to the poses written: the skeleton's own size.
    let size = frame.size;
    let targets = frame.targets.map(|t| t.map(|t| Target { wrist: scale(t.wrist, 1.0 / size), ..t }));
    let changes = {
        let p = unsafe { std::slice::from_raw_parts(parents as *const i16, n) };
        let poses = unsafe { std::slice::from_raw_parts(first as *const Bone, m) };
        let indices = unsafe { std::slice::from_raw_parts(table as *const i16, n) };
        let mut cache = RIG.lock().unwrap_or_else(|e| e.into_inner());
        if cache
            .as_ref()
            .is_none_or(|c| c.data != data || c.parents != p)
        {
            let Some(rig) = discover(p, poses, indices) else {
                static REJECTED: AtomicUsize = AtomicUsize::new(0);
                if REJECTED.swap(data, Relaxed) != data {
                    vr::log_msg(&format!(
                        "vr: IK cannot identify two distinct arms bones={n} model={m}"
                    ));
                }
                return None;
            };
            vr::log_msg(&format!(
                "vr: IK player rig bones={n} model={m} arms={:?}",
                rig.each_ref().map(|a| a.joints)
            ));
            let skeleton = gunplay::read_skeleton(data, p);
            let body = skeleton.as_ref().ok_or("no skeleton".to_string()).and_then(|(names, rest)| body::map(names, p, rest));
            vr::log_msg(&format!("vr: body rig found={} {}", body.is_ok(), body.as_ref().err().map_or("", String::as_str)));
            let body = body.ok();
            *cache = Some(Cache {
                body,
                watch: skeleton.as_ref().map(|(names, rest)| Watch::find(names, rest)).unwrap_or_default(),
                data,
                parents: p.to_vec(),
                rig,
                fingers: gunplay::read_finger_rigs(skeleton, p),
            });
        }
        let cache = cache.as_ref()?;
        let map = cache.body.as_ref().filter(|_| vr::body_ik() != 0);
        let live = |i: usize| {
            let b = *poses.get(usize::try_from(*indices.get(i)?).ok()?)?;
            valid(b).then(|| (qnorm(orientation(b)), position(b)))
        };
        let posture = body::Posture { lean: scale(frame.posture.lean, 1.0 / size), ..frame.posture };
        let posture = (vr::body_ik() == 2).then_some(&posture);
        posed = map.and_then(|map| {
            let mut state = BODY.lock().unwrap_or_else(|e| e.into_inner());
            body::pose(map, live, targets, posture, frame.when, state.get_or_insert_default())
        });
        if map.is_some() {
            static POSED: AtomicUsize = AtomicUsize::new(0);
            static FAILED: AtomicUsize = AtomicUsize::new(0);
            let count = if posed.is_some() { &POSED } else { &FAILED };
            let n = count.fetch_add(1, Relaxed);
            if n < 5 || n % 900 == 0 {
                vr::log_msg(&format!(
                    "vr: body posed={} ({n}) {:.2?} wrists={:.2?} joints={:.2?}",
                    posed.is_some(), frame.posture, frame.targets.map(|t| t.map(|t| t.wrist)), posed.as_ref().map(|p| p.joints),
                ));
            }
        }
        watch = cache.watch.clone();
        let mut changes = plan_with_fists(
            &cache.rig,
            p,
            poses,
            indices,
            targets,
            vr::unarmed_fist_levels(),
            cache.body.as_ref(),
            posed.as_ref(),
            &mut watch,
            &mut wrists,
        )
        .or_else(|| {
            static UNPOSED: AtomicUsize = AtomicUsize::new(0);
            let n = UNPOSED.fetch_add(1, Relaxed);
            if n < 10 || n % 300 == 0 {
                let shoulders = cache.rig.each_ref().map(|a| live(a.joints[0]).map(|b| b.1));
                vr::log_msg(&format!("vr: arms left to the title ({n}) body={} shoulders={shoulders:.2?}", posed.is_some()));
            }
            None
        })?;
        // The rig's arms come in the order found; the fingers are left, right.
        let mut hands = [usize::MAX; 2];
        for arm in &cache.rig {
            let shoulder = usize::try_from(indices[arm.joints[0]]).ok().and_then(|i| poses.get(i));
            let side = cache.body.as_ref().and_then(|m| m.side_of(arm.joints[0]));
            hands[side.unwrap_or(usize::from(shoulder.is_some_and(|b| b[4] > 0.0)))] = arm.joints[2];
        }
        let index = |i: usize| indices.get(i).and_then(|&v| usize::try_from(v).ok());
        gunplay::pose_fingers(&cache.fingers, hands, index, &mut changes);
        changes
    };
    let mut saved = Restore {
        entries: Vec::with_capacity(changes.len()),
        _guard: guard,
    };
    for (idx, next) in changes {
        let ptr = (first + idx * 48) as *mut Bone;
        // SAFETY: unique validated model-space indices, complete plan already staged.
        unsafe {
            saved.entries.push((ptr, ptr.read_unaligned()));
            ptr.write_unaligned(next);
        }
    }
    // Publish only from the same player rig used by the main render palette.
    let actor = ACTOR.lock().unwrap_or_else(|e| e.into_inner());
    if !actor
        .as_ref()
        .is_some_and(|a| a.player == frame.player && a.instance == frame.instance)
    {
        return Some(saved);
    }
    if bind {
        SKELETON.store(s, Release);
        DATA.store(data, Release);
    }
    if s == SKELETON.load(Acquire) {
        // What the title attaches goes by the size drawn.
        let moved = |p: body::Posed| p.moved.into_iter().map(|m| m.map(|(from, to, turn)| (scale(from, size), scale(to, size), turn))).collect();
        *WORN.lock().unwrap_or_else(|e| e.into_inner()) =
            posed.map(|p| Worn { player: frame.player, when: frame.when, moved: moved(p) });
        // Read together with the wrists, in this order.
        let mut worn = WATCH.lock().unwrap_or_else(|e| e.into_inner());
        *worn = Some(watch.drawn(size));
        *WRISTS.lock().unwrap_or_else(|e| e.into_inner()) = wrists.map(|w: Option<Wrist>| {
            w.map(|motion| Motion {
                motion: motion.drawn(size),
                player: frame.player,
                body: frame.body,

                when: frame.when,
            })
        });
    }
    Some(saved)
}

fn primary(instance: usize, out: usize) -> bool {
    instance != 0 && matches!(out.checked_sub(instance), Some(0x268 | 0x2a8))
}

/// # Safety
/// Called only for a live title palette build. The returned guard must remain
/// on this thread until that build completes, then be dropped immediately.
pub unsafe fn before(s: usize, out: usize) -> Option<Restore> {
    if !vr::larp_arms() || s < 65536 {
        return None;
    }
    gunplay::show(s, 4);
    let instance = INSTANCE.load(Acquire);
    if instance == 0 {
        return None;
    }
    let mut main = primary(instance, out);
    let player = PLAYER.load(Acquire);
    let known = s == SKELETON.load(Acquire);
    // A different player model can submit its first palette in another slot.
    // Only bootstrap it from the exact local actor matrix, never from a
    // shared skeleton definition or a nearby NPC's world position.
    if !main && !known {
        if player == 0
            || unsafe { ((s + 8) as *const usize).read_unaligned() } != player.checked_add(0x40)?
        {
            return None;
        }
        let data = DATA.load(Acquire);
        main = data == 0;
        if !main && unsafe { ((s + 0x18) as *const usize).read_unaligned() } != data {
            return None;
        }
    }
    if !vr::first_person_on()
        || vr::in_vehicle()
        || !vr::head_tracking_live()
        || vr::cinematic_camera_active()
        || vr::look_locked()
    {
        return None;
    }
    let frame = (*ACTOR.lock().unwrap_or_else(|e| e.into_inner()))?;
    if frame.instance != instance
        || frame.player != player
        || frame.when.elapsed() >= Duration::from_millis(100)
    {
        return None;
    }
    let base = BASE.load(Acquire);
    if base == 0
        || read::<usize>(base.checked_add(PLAYER_SLOT)?)? != player
        || read::<usize>(player.checked_add(0x28)?)? != instance
    {
        return None;
    }
    let data = read::<usize>(s.checked_add(0x18)?)?;
    if !main && DATA.load(Acquire) != data {
        return None;
    }
    let guard = unsafe { apply(s, frame, main && (!known || DATA.load(Acquire) != data)) }?;
    let count = COUNT.fetch_add(1, Relaxed);
    if count % 600 == 0 {
        vr::log_msg(&format!("vr: arm posed {} ms after its camera", frame.when.elapsed().as_millis()));
        vr::log_msg(&format!(
            "vr: skeletal IK active palettes={} left={} right={} changed_bones={}",
            count + 1,
            frame.targets[0].is_some(),
            frame.targets[1].is_some(),
            guard.entries.len()
        ));
    }
    Some(guard)
}

// The title computes independent render matrices for held props. Reuse the
// solved wrist delta even after the animator's original palette is restored.
// Attachment layout from Kestrel Next 021b70b, kn-hle/src/aimtarget.rs.
#[derive(Clone)]
struct Wrist {
    chain: [V; 3],
    from: V,
    to: V,
    /// Where the controller had it; `to` differs only out of the arm's reach.
    goal: V,
    rotation: Q,
    delta: Q,
    bones: [u64; 64],
    /// Of `bones`, those outside the hand that were only near it (a cuff, but also a holster).
    worn: [u64; 64],
}
#[derive(Clone)]
struct Motion {
    motion: Wrist,
    player: usize,
    body: Matrix,

    when: Instant,
}
static WRISTS: Mutex<[Option<Motion>; 2]> = Mutex::new([None, None]);
static PROP_COUNT: AtomicUsize = AtomicUsize::new(0);

fn skipped(reason: &'static str, bone: i16, owner: bool) {
    static SKIPS: AtomicUsize = AtomicUsize::new(0);
    let n = SKIPS.fetch_add(1, Relaxed);
    if n < 12 || n % 1200 == 0 {
        vr::log_msg(&format!(
            "vr: IK attachment skipped={reason} bone={bone} player_parent={owner}"
        ));
    }
}

// Confirm proxy sockets over distinct animation samples. Several draws
// of a single pose cannot establish ownership.
#[derive(Clone, Copy)]
struct Candidate {
    key: (usize, u32, u32, usize),
    seen: Instant,
    count: u8,
}
static SOCKETS: Mutex<[Option<Candidate>; 2]> = Mutex::new([None, None]);

fn confirmed(slot: &mut Option<Candidate>, key: (usize, u32, u32, usize), now: Instant) -> bool {
    if let Some(c) = slot {
        if c.key == key && now.saturating_duration_since(c.seen) < Duration::from_millis(150) {
            if now > c.seen {
                c.count = c.count.saturating_add(1);
                c.seen = now;
            }
            return c.count >= 3;
        }
    }
    *slot = Some(Candidate {
        key,
        seen: now,
        count: 1,
    });
    false
}

/// The model's bounds in its model info (`entity + 0x20`): the sphere's centre and radius at
/// `+ 0x20`, the box's least corner at `+ 0x30`.
fn model_bounds(info: usize) -> Option<[f32; 7]> {
    let v = read::<[f32; 7]>(info.checked_add(0x20)?)?;
    let sane = v.iter().all(|f| f.is_finite() && f.abs() < 10.0)
        && (0.01..5.0).contains(&v[3])
        && (0..3).all(|i| v[4 + i] <= v[i]);
    sane.then_some(v)
}

/// The weapon's key, its size and whether the key stays the same between sessions and players.
/// The title's own model hash has not been located (the word at `+ 0x18` is flags, `0x200` for
/// every weapon), so the key is a hash of the model's exact bounds, which come from the
/// title's data. Without them it is made from the model info's address, for this session.
fn weapon_model(entity: usize) -> (u32, f32, bool) {
    let Some(info) = read::<usize>(entity + 0x20).filter(|&p| p >= 65536) else {
        return (0, 0.0, false);
    };
    // Ids start at 0x10000; `weapon_calib` drops the lower ones.
    match model_bounds(info) {
        Some(v) => (bounds_key(&v), v[3], true),
        None => ((info as u64 ^ (info as u64 >> 32)) as u32 | 0x1_0000, 0.0, false),
    }
}

/// FNV-1a over the exact bits.
fn bounds_key(v: &[f32; 7]) -> u32 {
    let h = v.iter().flat_map(|f| f.to_bits().to_le_bytes()).fold(0x811c_9dc5u32, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(0x0100_0193)
    });
    h | 0x1_0000
}

/// Logs each object newly carried by the right hand (first 64), with what its model info holds.
fn log_weapon_model(entity: usize, handle: u32, model: u32, used: u32, stable: bool, bone: usize, own: i16, source: &str) {
    static LOGGED: Mutex<Vec<(u32, u32)>> = Mutex::new(Vec::new());
    {
        let mut logged = LOGGED.lock().unwrap_or_else(|e| e.into_inner());
        if logged.len() >= 64 || logged.contains(&(handle, model)) {
            return;
        }
        logged.push((handle, model));
    }
    let dump = |at: usize, n: usize| -> String {
        (0..n)
            .map(|i| read::<u32>(at.wrapping_add(i * 4)).map_or("--------".into(), |w| format!("{w:08x}")))
            .collect::<Vec<String>>()
            .join(" ")
    };
    let info = read::<usize>(entity + 0x20).unwrap_or(0);
    let at = |off: usize| read::<usize>(info.wrapping_add(off)).unwrap_or(0);
    vr::log_msg(&format!(
        "vr: weapon in right hand model={model:08x} uses={used:08x} stable={stable} handle={handle:08x} \
         bone={bone} own={own} source={source} calibration={:?} info=[{}] +08=[{}] +10=[{}]",
        vr::weapon_calib(used),
        dump(info, 24),
        dump(at(8), 12),
        dump(at(0x10), 12),
    ));
}

/// A short name in the title's memory.
fn read_name(at: usize) -> Option<String> {
    let mut out = String::new();
    for i in 0..6 {
        for b in read::<[u8; 8]>(at.checked_add(i * 8)?)? {
            match b {
                0 => return (out.len() >= 3).then_some(out),
                b if b.is_ascii_alphanumeric() || b"_.-".contains(&b) => out.push(b as char),
                _ => return None,
            }
        }
    }
    None
}

/// Whether `at` looks like a skeleton; the number of its parts. Field offsets are from
/// dariulone/VI-vr-port (GPL-3.0-or-later), crates/vi-vr-proxy/src/vrik_hooks.rs.
fn skeleton_parts(at: usize) -> Option<usize> {
    if at < 0x1_0000 || at >> 47 != 0 || at % 8 != 0 {
        return None;
    }
    let [base, total, active] = read::<[u32; 3]>(at + 0x1d0)?;
    let parts = read::<u32>(at + 20)?;
    let sane = (1..=512).contains(&base) && (base..=1024).contains(&total) && (1..=total).contains(&active);
    if !sane || !(1..=32).contains(&parts) {
        return None;
    }
    let first = read::<usize>(at + 24)?;
    let bones = read::<usize>(first.checked_add(0x28)?)?;
    read_name(read::<usize>(bones.checked_add(0x30)?)?)?;
    Some(parts as usize)
}

/// Finds a weapon's skeleton: how it was reached, its address and its number of parts. It is
/// searched for among the pointers of the entity and one step on; nothing of the title is called.
fn find_skeleton(entity: usize) -> Option<(String, usize, usize)> {
    let known = read::<usize>(entity + 0xf0).and_then(|p| read::<usize>(p.checked_add(0x10)?));
    if let Some((s, n)) = known.and_then(|s| Some((s, skeleton_parts(s)?))) {
        return Some(("+f0+10".to_owned(), s, n));
    }
    let pointers = |at: usize| read::<[usize; 32]>(at).unwrap_or_default();
    let first: Vec<usize> = pointers(entity).into_iter().chain(pointers(entity.wrapping_add(0x100))).collect();
    for (i, &p) in first.iter().enumerate() {
        if let Some(n) = skeleton_parts(p) {
            return Some((format!("+{:x}", i * 8), p, n));
        }
        if p < 0x1_0000 || p >> 47 != 0 {
            continue;
        }
        for (j, q) in pointers(p).into_iter().enumerate() {
            if let Some(n) = skeleton_parts(q) {
                return Some((format!("+{:x}+{:x}", i * 8, j * 8), q, n));
            }
        }
    }
    None
}

/// A bone of a weapon: its part, its name in lower case and its place in that part.
struct Point {
    part: usize,
    first: bool,
    name: String,
    at: V,
}

/// Where a bone is, from the inverse of its rest matrix (row vectors).
fn rest_place(m: &[f32; 16]) -> V {
    std::array::from_fn(|j| -(0..3).map(|k| m[12 + k] * m[j * 4 + k]).sum::<f32>())
}

fn read_points(skeleton: usize, parts: usize) -> Vec<Point> {
    let mut out = Vec::new();
    for part in 0..parts.min(16) {
        let Some(data) = read::<usize>(skeleton + 24 + 8 * part).filter(|&d| d >= 0x1_0000 && d >> 47 == 0) else {
            continue;
        };
        let count = read::<u16>(data + 0x6c).unwrap_or(0).min(256) as usize;
        let (Some(bones), Some(inverse)) = (read::<usize>(data + 0x28), read::<usize>(data + 0x30)) else { continue };
        for bone in 0..count {
            let name = read::<usize>(bones.wrapping_add(bone * 0x50 + 0x30)).and_then(read_name);
            let place = read::<[f32; 16]>(inverse.wrapping_add(bone * 64)).map(|m| rest_place(&m));
            if let Some((name, at)) = name.zip(place).filter(|(_, p)| p.iter().all(|v| v.abs() < 3.0)) {
                out.push(Point { part, first: bone == 0, name: name.to_ascii_lowercase(), at });
            }
        }
    }
    out
}

/// Where a part's origin is on the weapon. A part's first bone `AAP_x` sits on a bone `WAP_x`
/// of another part, up to the weapon's own.
fn part_origin(points: &[Point], part: usize, depth: usize) -> Option<V> {
    if part == 0 {
        return Some([0.0; 3]);
    }
    let root = points.iter().find(|p| p.part == part && p.first)?.name.strip_prefix("aap_")?;
    let on = points.iter().find(|p| p.part != part && p.name.strip_prefix("wap_") == Some(root))?;
    (depth < 6).then(|| part_origin(points, on.part, depth + 1)).flatten().map(|o| add(o, on.at))
}

/// The right hand's grip and the left hand's support point on the weapon (+X muzzle, +Y left,
/// +Z up). Bone names from dariulone/VI-vr-port (GPL-3.0-or-later).
fn grip_points(points: &[Point]) -> Option<(V, V)> {
    let find = |names: &[&str]| {
        names.iter().find_map(|n| {
            points.iter().filter(|p| p.name == *n).find_map(|p| Some(add(part_origin(points, p.part, 0)?, p.at)))
        })
    };
    let grip = find(&["wpn_anim_gripprimary", "wpn_loc_gripprimary", "gun_gripr"])?;
    let support = find(&["wpn_anim_gripsecondary", "wpn_loc_gripsecondary", "gun_gripl", "wpn_anim_frontgrip", "wap_frontgrip"])?;
    let d = sub(support, grip);
    (length(d) < 0.8 && d[0] > -0.10).then_some((grip, support))
}

/// [`grip_points`] of the weapon in hand, read once per model. A model still loading is tried
/// again; without points the usual places on a weapon of its size are used.
fn weapon_points(entity: usize, model: u32, size: f32) -> (V, V) {
    struct Known {
        model: u32,
        points: Option<(V, V)>,
        tries: u32,
        at: Instant,
    }
    static KNOWN: Mutex<Vec<Known>> = Mutex::new(Vec::new());
    let usual = ([-0.02, 0.0, -0.02], if size >= LONG_WEAPON { [0.26, 0.0, 0.01] } else { [-0.03, 0.0, -0.02] });
    let mut known = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let i = known.iter().position(|k| k.model == model).unwrap_or_else(|| {
        known.push(Known { model, points: None, tries: 0, at: Instant::now() });
        known.len() - 1
    });
    let k = &mut known[i];
    if k.points.is_none() && k.tries < 5 && (k.tries == 0 || k.at.elapsed() > Duration::from_secs(1)) {
        k.tries += 1;
        k.at = Instant::now();
        k.points = find_skeleton(entity).and_then(|(_, s, n)| grip_points(&read_points(s, n)));
        vr::log_msg(&format!("vr: weapon hold model={model:08x} size={size:.2} try={} grip,support={:.3?}", k.tries, k.points));
    }
    k.points.unwrap_or(usual)
}

/// Logs the named points of a weapon's skeleton (grips, muzzle, stock) once per model.
fn log_weapon_points(entity: usize, model: u32) {
    static DONE: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    {
        let mut done = DONE.lock().unwrap_or_else(|e| e.into_inner());
        if done.len() >= 24 || done.contains(&model) {
            return;
        }
        done.push(model);
    }
    let Some((path, skeleton, parts)) = find_skeleton(entity) else {
        vr::log_msg(&format!("vr: weapon points model={model:08x}: no skeleton found"));
        return;
    };
    vr::log_msg(&format!("vr: weapon points model={model:08x} path={path} parts={parts}"));
    for part in 0..parts.min(16) {
        let Some(data) = read::<usize>(skeleton + 24 + 8 * part).filter(|&d| d >= 0x1_0000 && d >> 47 == 0) else {
            continue;
        };
        let count = read::<u16>(data + 0x6c).unwrap_or(0).min(256) as usize;
        let bones = read::<usize>(data + 0x28).unwrap_or(0);
        let inverse = read::<usize>(data + 0x30).unwrap_or(0);
        let mut names = Vec::new();
        for bone in 0..count {
            let name = read::<usize>(bones.wrapping_add(bone * 0x50 + 0x30)).and_then(read_name).unwrap_or_default();
            let low = name.to_ascii_lowercase();
            if ["grip", "muzzle", "stock", "sight"].iter().any(|w| low.contains(w)) {
                let m = read::<[f32; 16]>(inverse.wrapping_add(bone * 64)).unwrap_or_default();
                vr::log_msg(&format!("vr: weapon point model={model:08x} part={part} bone={bone} {name} inverse={m:.3?}"));
            }
            names.push(name);
        }
        vr::log_msg(&format!("vr: weapon bones model={model:08x} part={part} [{}]", names.join(" ")));
    }
}

/// The calibration turn in the hand's frame (+X ahead, +Y up, +Z right): yaw about up,
/// then pitch about right, then roll about ahead, in degrees.
fn calib_turn(pitch: f32, yaw: f32, roll: f32) -> Q {
    let axis = |v: V, deg: f32| {
        let h = deg.to_radians() * 0.5;
        let s = h.sin();
        [v[0] * s, v[1] * s, v[2] * s, h.cos()]
    };
    // Muzzle up for +pitch: turning +X toward +Y is a turn about +Z.
    // Muzzle right for +yaw: turning +X toward +Z is a turn about -Y.
    // Clockwise from behind for +roll: turning +Y toward +Z is a turn about +X.
    qnorm(qmul(qmul(axis([0.0, -1.0, 0.0], yaw), axis([0.0, 0.0, 1.0], pitch)), axis([1.0, 0.0, 0.0], roll)))
}

/// The rotation of `rows` in the hand's frame; `None` unless its axes are a plain rotation.
fn grip_of(rows: &Matrix, axes: [V; 3], hand: Q) -> Option<Q> {
    let mut l = [[0.0; 3]; 3];
    for i in 0..3 {
        let v = unit(xyz(rows[i]))?;
        l[i] = qrot(conj(hand), axes.map(|a| dot(a, v)));
    }
    (dot(cross(l[0], l[1]), l[2]) > 0.98).then(|| qfrom_columns(l[0], l[1], l[2]))
}

/// Learns the rotation a weapon is held at once its draw is over. The animation turns the
/// weapon in the hand while it is drawn or reloaded; whatever rotation was caught then used to
/// stay for as long as the weapon was held.
struct Settle {
    model: u32,
    start: Instant,
    seen: Instant,
    /// The rotation held still since `since`.
    at: Q,
    since: Instant,
    done: bool,
}
static SETTLE: Mutex<Option<Settle>> = Mutex::new(None);

impl Settle {
    /// One frame of `model` at `live`. True once per time the weapon is taken in hand, when it
    /// has been still long enough (longer than a pause in the slow motion of the weapon wheel).
    fn step(slot: &mut Option<Self>, model: u32, live: Q, now: Instant) -> bool {
        let gap = |t: Instant| now.saturating_duration_since(t);
        let s = match slot {
            Some(s) if s.model == model && gap(s.seen) < Duration::from_millis(500) => s,
            _ => {
                *slot = Some(Self { model, start: now, seen: now, at: live, since: now, done: false });
                return false;
            }
        };
        s.seen = now;
        // Half the turn between the two has this cosine: 1.5 degrees apart.
        let still = live.iter().zip(s.at).map(|(a, b)| a * b).sum::<f32>().abs() > 0.999_914;
        if !still {
            s.at = live;
            s.since = now;
        }
        if s.done || gap(s.start) < Duration::from_millis(1500) || gap(s.since) < Duration::from_millis(700) {
            return false;
        }
        s.done = true;
        true
    }
}

// Cache the attachment in wrist space, never in a previous world frame.
type SocketKey = (usize, u32, u32, usize, i16);
struct Binding {
    key: SocketKey,
    seen: Instant,
    local: [V; 4],
    /// Distance from the animated wrist (`wrist.from`) to the prop when `local` was latched.
    /// If the draw animation brings the weapon closer to the palm on subsequent frames, we
    /// re-latch so weapons never freeze floating mid-draw away from the fingers.
    anim_dist: f32,
}
static BINDINGS: Mutex<[Option<Binding>; 2]> = Mutex::new([None, None]);

impl Binding {
    fn fresh(&self, key: SocketKey, now: Instant) -> bool {
        // Keep the socket latched across brief hitches, pauses, or 3x FG pacing so the
        // weapon does not randomly re-latch mid-animation with a different hand offset.
        self.key == key && now.saturating_duration_since(self.seen) < Duration::from_millis(2000)
    }

    fn place(
        slot: &mut Option<Self>,
        key: SocketKey,
        time: Instant,
        wrist: &Wrist,
        body: Matrix,
        rows: Matrix,
    ) -> Option<Matrix> {
        Self::place_with_anim_body(slot, key, time, wrist, body, body, rows)
    }

    fn place_with_anim_body(
        slot: &mut Option<Self>,
        key: SocketKey,
        time: Instant,
        wrist: &Wrist,
        anim_body: Matrix,
        body: Matrix,
        mut rows: Matrix,
    ) -> Option<Matrix> {
        let axes = basis(body)?;
        let origin = world(body[3]);
        let world_dir = |v: V| {
            add(
                add(scale(axes[0], v[0]), scale(axes[1], v[1])),
                scale(axes[2], v[2]),
            )
        };
        let anim_axes = basis(body)?;
        let anim_origin = world(body[3]);
        let anim_rel = sub(world(rows[3]), anim_origin);
        let anim_dist = length(sub(
            anim_axes.map(|a| dot(a, anim_rel)),
            wrist.from,
        ));
        let needs_latch = match slot.as_ref() {
            Some(b) if b.fresh(key, time) => {
                // Only re-latch if the initial latch happened mid-draw (> 12 cm from the
                // wrist) and the draw animation has brought the weapon noticeably closer.
                // Never re-latch during normal walking/idle sway.
                b.anim_dist > 0.12 && anim_dist.is_finite() && anim_dist + 0.006 < b.anim_dist
            }
            _ => true,
        };
        if needs_latch {
            let posed = wrist.transform(body, rows)?;
            let anim_world_dir = |v: V| {
                add(
                    add(scale(anim_axes[0], v[0]), scale(anim_axes[1], v[1])),
                    scale(anim_axes[2], v[2]),
                )
            };
            let relative = |v: V| qrot(conj(wrist.rotation), anim_axes.map(|a| dot(a, v)));
            let offset = relative(sub(
                sub(world(posed[3]), anim_origin),
                anim_world_dir(wrist.to),
            ));
            let local = [
                relative(xyz(posed[0])),
                relative(xyz(posed[1])),
                relative(xyz(posed[2])),
                offset,
            ];
            static LATCHES: AtomicUsize = AtomicUsize::new(0);
            let n = LATCHES.fetch_add(1, Relaxed);
            if n < 40 || n % 50 == 0 {
                vr::log_msg(&format!(
                "vr: IK weapon latched offset_mm=[fwd={:.1}, up={:.1}, right={:.1}] anim_dist_mm={:.1}",
                offset[0] * 1000.0,
                offset[1] * 1000.0,
                offset[2] * 1000.0,
                anim_dist * 1000.0
            ));
            }
            *slot = Some(Self {
                key,
                seen: time,
                local,
                anim_dist,
            });
        }
        let binding = slot.as_mut()?;
        binding.seen = time;
        let rotate = |v| world_dir(qrot(wrist.rotation, v));
        for i in 0..3 {
            rows[i][..3].copy_from_slice(&rotate(binding.local[i]));
        }
        let p = add(add(origin, world_dir(wrist.to)), rotate(binding.local[3]));
        let sector = sub(world(rows[3]), xyz(rows[3]));
        rows[3][..3].copy_from_slice(&sub(p, sector));
        rows.iter()
            .all(|row| row[..3].iter().all(|x| x.is_finite()))
            .then_some(rows)
    }
}

impl Motion {
    fn distance_from_animation(&self, rows: Matrix) -> Option<f32> {
        let axes = basis(self.body)?;
        let relative = sub(world(rows[3]), world(self.body[3]));
        Some(length(sub(
            axes.map(|a| dot(a, relative)),
            self.motion.from,
        )))
    }
}

impl Wrist {
    /// The same for the body as drawn, `size` times its skeleton.
    fn drawn(self, size: f32) -> Self {
        let at = |v: V| scale(v, size);
        Self { chain: self.chain.map(at), from: at(self.from), to: at(self.to), goal: at(self.goal), ..self }
    }

    // Re-evaluate the same reach-limited pose as the skinning pass.
    // Rotate the stored animation delta too, so rebinding remains local.
    fn refreshed(&self, goal: Target) -> Option<Self> {
        // The elbow's side does not change where the hand ends.
        let to = solve(self.chain, goal.wrist, false)?[2];
        let turn = qmul(goal.rotation, conj(self.rotation));
        Some(Self {
            to,
            rotation: goal.rotation,
            delta: qnorm(qmul(turn, self.delta)),
            ..self.clone()
        })
    }

    /// Stands in for a missing arm pose: the wrist where the controller has it.
    fn on_controller(goal: Target, bone: usize) -> Self {
        let mut bones = [0; 64];
        if bone < 4096 {
            bones[bone / 64] = 1 << (bone % 64);
        }
        Self {
            chain: [[0.0; 3]; 3],
            // Far from any prop, so nothing is measured or learned against it.
            from: [0.0, 0.0, -100.0],
            to: goal.wrist,
            goal: goal.wrist,
            rotation: goal.rotation,
            delta: [0.0, 0.0, 0.0, 1.0],
            bones,
            worn: [0; 64],
        }
    }

    /// The same hand where a newer camera has the controller.
    fn moved_to(&self, t: Target) -> Self {
        Self {
            to: add(t.wrist, sub(self.to, self.goal)),
            goal: t.wrist,
            rotation: t.rotation,
            delta: qnorm(qmul(qmul(t.rotation, conj(self.rotation)), self.delta)),
            ..self.clone()
        }
    }

    fn only_near(&self, bone: usize) -> bool {
        bone < 4096 && self.worn[bone / 64] & (1u64 << (bone % 64)) != 0
    }

    fn carries(&self, bone: usize) -> bool {
        bone < 4096 && self.bones[bone / 64] & (1u64 << (bone % 64)) != 0
    }
    fn transform(&self, body: Matrix, mut rows: Matrix) -> Option<Matrix> {
        let axes = basis(body)?;
        let to_model = |v: V| axes.map(|axis| dot(axis, v));
        let from_model = |v: V| {
            add(
                add(scale(axes[0], v[0]), scale(axes[1], v[1])),
                scale(axes[2], v[2]),
            )
        };
        let origin = world(body[3]);
        let p = to_model(sub(world(rows[3]), origin));
        let offset = sub(p, self.from);
        if !length(offset).is_finite() || length(offset) > 1.2 {
            return None;
        }
        let next = add(origin, from_model(add(self.to, qrot(self.delta, offset))));
        let sector = sub(world(rows[3]), xyz(rows[3]));
        rows[3][..3].copy_from_slice(&sub(next, sector));
        for row in &mut rows[..3] {
            let direction = from_model(qrot(self.delta, to_model(xyz(*row))));
            row[..3].copy_from_slice(&direction);
        }
        rows.iter()
            .all(|r| r[..3].iter().all(|x| x.is_finite()))
            .then_some(rows)
    }
}

/// The grip for a weapon whose own is not known yet, while its draw animation runs. The
/// weapons measured so far all settle within about 12 degrees of it.
const USUAL_GRIP: Q = [-0.5731, 0.1630, 0.0866, 0.7984];
/// Within this of the animated wrist the title's animation has the prop in the hand.
const IN_HAND: f32 = 0.18;
/// Bounding radius from which a weapon is a long one (pistols 0.13 m, rifles 0.44 m and up).
const LONG_WEAPON: f32 = 0.20;

/// Whether the record attaches a prop to our own player. The parent's address at `+ 0x10` is
/// from dariulone/VI-vr-port (GPL-3.0-or-later), crates/vi-vr-proxy/src/vrik_hooks.rs.
fn attached_to(record: usize, player: usize) -> bool {
    player >= 65536 && read::<usize>(record + 0x10) == Some(player)
}

/// The weapon last drawn from the right hand's own bones, and when.
static RIGHT_HELD: Mutex<Option<(u32, Instant)>> = Mutex::new(None);

/// Whether the right hand is free for `handle`: nothing else was in it just now.
fn right_hand_free(held: Option<(u32, Instant)>, handle: u32, now: Instant) -> bool {
    held.is_none_or(|(h, at)| h == handle || now.saturating_duration_since(at) > Duration::from_millis(300))
}

/// A long weapon already known in the right hand. Draw and carry animations pass these
/// through the left one.
fn known_long_weapon(entity: usize) -> bool {
    let (model, size, stable) = weapon_model(entity);
    stable && size >= LONG_WEAPON && (vr::weapon_grip(model).is_some() || vr::weapon_is_calibrated(model))
}

/// Logs how a weapon reaches the hand, on each change (first 200).
fn log_weapon_route(handle: u32, bone: usize, source: &'static str, dist: Option<f32>) {
    static LAST: Mutex<Option<(u32, usize)>> = Mutex::new(None);
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    if *last != Some((handle, bone)) {
        *last = Some((handle, bone));
        if COUNT.fetch_add(1, Relaxed) < 200 {
            let mm = dist.map(|d| (d * 1000.0).round());
            vr::log_msg(&format!("vr: weapon to right hand handle={handle:08x} bone={bone} source={source} anim_dist_mm={mm:?}"));
        }
    }
}

/// # Safety
/// Called on the title's attachment thread with its verified record lookup,
/// a live entity, and a successfully populated world transform.
pub unsafe fn attached(entity: usize, out: *mut Matrix, lookup: extern "system" fn(u32) -> usize) {
    if !vr::larp_arms()
        || entity < 65536
        || out.is_null()
        || !vr::first_person_on()
        || vr::in_vehicle()
        || !vr::head_tracking_live()
        || vr::cinematic_camera_active()
        || vr::look_locked()
    {
        return;
    }
    let player = PLAYER.load(Acquire);
    if player == 0 || INSTANCE.load(Acquire) == 0 {
        return;
    }
    static DRAWS: AtomicUsize = AtomicUsize::new(0);
    if DRAWS.fetch_add(1, Relaxed) == 0 {
        vr::log_msg("vr: IK attachment callback received first draw");
    }
    let rows = unsafe { out.read_unaligned() };
    let Some(frame) = *ACTOR.lock().unwrap_or_else(|e| e.into_inner()) else {
        return;
    };
    if frame.player != player
        || frame.when.elapsed() >= Duration::from_millis(300)
        || length(sub(world(frame.body[3]), world(rows[3]))) > 3.0
    {
        return;
    }
    let Some(handle) = read::<u32>(entity + 0x9c) else {
        return;
    };
    let record = lookup(handle);
    if record < 65536 {
        skipped("no-record", -1, false);
        return;
    }
    let Some(parent) = read::<u32>(record + 0xa0) else {
        return;
    };
    let Some(owner) = read::<u32>(player + 0x9c) else {
        return;
    };
    let direct = owner == parent;
    let Some(pair) = read::<u32>(record + 0x148) else {
        return;
    };
    let raw = pair as i16;
    let own = (pair >> 16) as i16;
    let Ok(bone) = usize::try_from(raw) else {
        skipped("no-bone", raw, direct);
        return;
    };
    // Both of the same pose.
    let (watch, mut wrists) = {
        let watch = WATCH.lock().unwrap_or_else(|e| e.into_inner());
        let wrists = WRISTS.lock().unwrap_or_else(|e| e.into_inner()).clone();
        ((own < 0).then(|| watch.clone()).flatten(), wrists)
    };
    let posed_wrists = (own < 0).then(|| wrists.clone());
    // LarpCity VR: with the arm's pose missing (the title skips it at times, for one when the
    // weapon is aimed far from the view), the weapon in hand follows the controller itself.
    let live = |w: &Motion| w.player == player && w.when.elapsed() < Duration::from_millis(300);
    let in_hand = || (*HOLD.lock().unwrap_or_else(|e| e.into_inner())).is_some_and(|c| c.handle == handle && c.bones == pair);
    if !wrists[1].as_ref().is_some_and(live) && own >= 0 && attached_to(record, player) && in_hand() {
        wrists[1] = frame.targets[1].map(|t| Motion {
            motion: Wrist::on_controller(t, bone),
            player,
            body: frame.body,
            when: frame.when,
        });
        static STOOD_IN: AtomicUsize = AtomicUsize::new(0);
        let n = STOOD_IN.fetch_add(1, Relaxed);
        if n < 20 || n % 1000 == 0 {
            vr::log_msg(&format!("vr: weapon follows the controller without the arm's pose ({n}) handle={handle:08x} bone={bone}"));
        }
    }
    // LarpCity VR: the title asks for the weapon's place after the new camera but before the
    // arm is posed for it. With the pose of the camera before, the weapon would bob in the still
    // hand by as much as the view moved since.
    if vr::weapon_sync() != 0 {
        for (side, w) in wrists.iter_mut().enumerate() {
            let (Some(w), Some(t)) = (w, frame.targets[side]) else { continue };
            if w.player == player && frame.when > w.when && w.when.elapsed() < Duration::from_millis(300) {
                static LATE: AtomicUsize = AtomicUsize::new(0);
                let n = LATE.fetch_add(1, Relaxed);
                if n < 5 || n % 3000 == 0 {
                    let mm = length(sub(t.wrist, w.motion.goal)) * 1000.0;
                    vr::log_msg(&format!("vr: weapon asked before the arm's pose ({n}) side={side} pose_ms={} camera_ms={} apart_mm={mm:.1}", w.when.elapsed().as_millis(), frame.when.elapsed().as_millis()));
                }
                w.motion = w.motion.moved_to(t);
            }
        }
    }
    if let Some(posed) = posed_wrists.filter(|_| attached_to(record, player)) {
        let watch = watch.filter(|w| w.bones.contains(&bone));
        let side = watch.as_ref().and_then(|w| w.worn).map(|w| w.0);
        if let Some((watch, side)) = watch.zip(side).filter(|(_, side)| frame.targets[*side].is_some())
            && let (Some(was), Some(now)) = (&posed[side], wrists[side].as_ref().filter(|w| live(w)))
        {
            // The record has the bone's place seen from the dial, which is not turned against it.
            let off = read::<V>(record + 0x30).filter(|&v| length(v) < 0.03).map_or([0.0; 3], |v| scale(v, -1.0));
            if let Some(new) = watch.carry(bone, off, &was.motion, &now.motion, frame.body, rows) {
                // SAFETY: the title's own output matrix, checked for null above.
                unsafe {
                    out.write_unaligned(new);
                }
            }
            return;
        }
    }
    for (side, wrist) in wrists.iter().enumerate() {
        let Some(w) = wrist else { continue };
        if w.player != player
            || frame.targets[side].is_none()
            || w.when.elapsed() >= Duration::from_millis(300)
            || !w.motion.carries(bone)
        {
            continue;
        }
        // LarpCity VR: a weapon on our own player goes to the hand however far the draw
        // animation still has it from the wrist, and a long one carried on the left hand goes
        // to the right controller while that hand holds nothing else.
        let ours = own >= 0 && attached_to(record, player);
        if ours && w.motion.only_near(bone) {
            // A weapon in its holster or on the back, with the hand passing by.
            continue;
        }
        let (mut side, mut w, mut moved) = (side, w, false);
        if side == 0 && ours && known_long_weapon(entity) {
            let held = *RIGHT_HELD.lock().unwrap_or_else(|e| e.into_inner());
            let right = wrists[1].as_ref().filter(|r| {
                r.player == player && frame.targets[1].is_some() && r.when.elapsed() < Duration::from_millis(300)
            });
            if let Some(right) = right.filter(|_| right_hand_free(held, handle, Instant::now())) {
                (side, w, moved) = (1, right, true);
            }
        }
        let anim_dist = if moved { None } else { w.distance_from_animation(rows) };
        let near = anim_dist.is_some_and(|d| d < IN_HAND);
        // First-person arms can use a separate parent handle. Require the
        // exact hand subtree AND a model socket close to the animated
        // wrist, or a verified one-hop attachment back to our actor.
        let key = (player, parent, handle, bone, own);
        let mut bindings = BINDINGS.lock().unwrap_or_else(|e| e.into_inner());
        let slot = &mut bindings[side];
        let bound = slot.as_ref().is_some_and(|b| b.fresh(key, w.when));
        let mut source = "player";
        if moved {
            source = "left-hand";
        } else if ours {
            source = "own";
        } else if !direct {
            if parent == u32::MAX || parent == handle || owner == u32::MAX {
                skipped("invalid-parent", raw, false);
                return;
            }
            let link = lookup(parent);
            if link >= 65536 && link != record && read::<u32>(link + 0xa0) == Some(owner) {
                source = "child";
            } else if own >= 0 && bound {
                source = "bound";
            } else if own >= 0 && near {
                let mut slots = SOCKETS.lock().unwrap_or_else(|e| e.into_inner());
                if !confirmed(&mut slots[side], (player, parent, handle, bone), w.when) {
                    skipped("confirming-socket", raw, false);
                    return;
                }
                source = "socket";
            } else {
                skipped("unmatched-parent", raw, false);
                return;
            }
        }
        // Use `frame.body` (locked to the render/camera frame) instead of racing live
        // `player + 0x40` against the simulation thread while moving, which could jump the
        // weapon one movement step ahead of the hand on occasional frames under AFW/FG.
        let body = frame.body;
        // Keep the weapon strictly glued to the skinned hand skeleton's wrist pose
        // (`&w.motion`) instead of jumping ahead to `frame.targets` before the hand mesh
        // has been re-skinned (which caused 10-30 mm weapon/hand separation during motion).
        let wrist = &w.motion;
        // LarpCity VR: the weapon model, and the weapon whose calibration applies. A part drawn
        // along with it (a magazine) must not take over the weapon's latch.
        let weapon = (side == 1 && own >= 0).then(|| {
            let (model, size, stable) = weapon_model(entity);
            let own_weapon = ours && gunplay::is_weapon(player, entity, handle);
            let used = vr::note_weapon_in_hand(model, size, stable, own_weapon);
            log_weapon_model(entity, handle, model, used, stable, bone, own, source);
            if model == used {
                log_weapon_route(handle, bone, source, anim_dist);
                if !moved {
                    *RIGHT_HELD.lock().unwrap_or_else(|e| e.into_inner()) = Some((handle, Instant::now()));
                }
            }
            (model, used)
        });
        let part = weapon.is_some_and(|(model, used)| model != used);
        let new = if moved {
            // Placed whole below, by the palm and the grip.
            Some(rows)
        } else if own >= 0 && !part {
            let placed = Binding::place_with_anim_body(slot, key, w.when, wrist, w.body, body, rows);
            placed.or((side == 1 && ours).then_some(rows))
        } else {
            wrist.transform(body, rows)
        };
        drop(bindings);
        if let Some(mut new) = new {
            if side == 1 && own >= 0 {
                // Anchor right-hand weapons to a fixed canonical palm socket in wrist-local
                // coordinates (+X = ahead, +Y = up, +Z = right) so the grip sits in the exact
                // same millimeter spot in the hand regardless of what walk/aim/draw animation
                // was active when the weapon latched.
                let Some(axes) = basis(body) else { return };
                let world_dir = |v: V| {
                    add(
                        add(scale(axes[0], v[0]), scale(axes[1], v[1])),
                        scale(axes[2], v[2]),
                    )
                };
                let mut palm = add(
                    add(world(body[3]), world_dir(wrist.to)),
                    world_dir(qrot(wrist.rotation, palm_socket())),
                );
                // The weapon keeps one rotation in the hand, whatever animation was running
                // when it was taken: the grip it was calibrated on, or the one learned.
                let used = weapon.map_or(0, |(_, used)| used);
                // Mid-draw the animation's rotation says nothing about the grip.
                let mid_draw = moved || (ours && !near);
                let live = (!mid_draw).then(|| wrist.transform(body, rows)).flatten();
                let live = live.and_then(|m| grip_of(&m, axes, wrist.rotation)).or(mid_draw.then_some(USUAL_GRIP));
                if let Some(live) = live.filter(|_| !part && used != 0) {
                    let settled = !mid_draw && Settle::step(&mut SETTLE.lock().unwrap_or_else(|e| e.into_inner()), used, live, w.when);
                    if settled {
                        log_weapon_points(entity, used);
                        let was = vr::weapon_grip(used);
                        let kept = vr::learn_weapon_grip(used, live);
                        let apart = was.map(|q| {
                            let d = q.iter().zip(live).map(|(a, b)| a * b).sum::<f32>().abs().min(1.0);
                            (2.0 * d.acos()).to_degrees()
                        });
                        vr::log_msg(&format!("vr: weapon grip still model={used:08x} kept={kept} apart_deg={apart:.1?} grip={live:.4?}"));
                    }
                    // Until a grip is known the weapon follows the draw animation.
                    let grip = vr::weapon_grip(used).unwrap_or(live);
                    for (i, unit_axis) in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().enumerate() {
                        let size = length(xyz(new[i]));
                        let v = world_dir(qrot(wrist.rotation, qrot(grip, unit_axis)));
                        new[i][..3].copy_from_slice(&scale(v, size));
                    }
                }
                // LarpCity VR: per-weapon grip calibration from F10 (`vr::weapon_calib`).
                let c = vr::weapon_calib(used);
                if !part && used != 0 {
                    let turn = qmul(calib_turn(c[3] as f32, c[4] as f32, c[5] as f32), vr::weapon_grip(used).unwrap_or(USUAL_GRIP));
                    let origin = add(palm_socket(), [c[0] as f32 * 0.001, c[1] as f32 * 0.001, c[2] as f32 * 0.001]);
                    gunplay::note(player, entity, handle, used);
                    let (grip, support) = weapon_points(entity, used, weapon_model(entity).1);
                    let place = |p: V| add(origin, qrot(turn, p));
                    let hold = Hold { turn, origin, grip: place(grip), support: place(support), adjust: std::array::from_fn(|i| c[6 + i]) };
                    *HOLD.lock().unwrap_or_else(|e| e.into_inner()) = Some(Carried { hold, drawn: Instant::now(), entity, handle, record, bones: pair });
                }
                if c[..6] != [0; 6] {
                    let off = [c[0] as f32 * 0.001, c[1] as f32 * 0.001, c[2] as f32 * 0.001];
                    palm = add(palm, world_dir(qrot(wrist.rotation, off)));
                    let turn = calib_turn(c[3] as f32, c[4] as f32, c[5] as f32);
                    let to_body = |v: V| axes.map(|a| dot(a, v));
                    for i in 0..3 {
                        let local = qrot(conj(wrist.rotation), to_body(xyz(new[i])));
                        let turned = world_dir(qrot(wrist.rotation, qrot(turn, local)));
                        new[i][..3].copy_from_slice(&turned);
                    }
                }
                let sector = sub(world(new[3]), xyz(new[3]));
                new[3][..3].copy_from_slice(&sub(palm, sector));
            }
            unsafe {
                out.write_unaligned(new);
            }
            if side == 1 && own >= 0 && !part {
                // Use the same view-space axis as the original model marker.
                if let (Some(axes), Some(axis)) = (basis(frame.view), unit(xyz(new[0]))) {
                    let gun = gunplay::is_gun(handle);
                    vr::set_visual_attachment(Some(if gun { axes.map(|a| dot(a, axis)) } else { AHEAD }));
                }
            }
            if PROP_COUNT.fetch_add(1, Relaxed) % 600 == 0 {
                vr::log_msg(&format!(
                    "vr: skeletal IK prop follows hand={side} bone={bone} source={source} palette_ms={}",
                    w.when.elapsed().as_millis(),
                ));
            }
        } else {
            skipped("transform", raw, direct);
        }
        return;
    }
    // A holster, a bag or a weapon on the back goes with the bone it hangs on.
    if attached_to(record, player) || direct {
        let worn = WORN.lock().unwrap_or_else(|e| e.into_inner());
        let place = worn.as_ref().filter(|w| w.player == player && w.when.elapsed() < Duration::from_millis(300));
        let place = place.and_then(|w| w.moved.get(bone).copied().flatten());
        if let Some((from, to, delta)) = place {
            let hung = Wrist { from, to, delta, ..Wrist::on_controller(Target { wrist: to, rotation: delta }, bone) };
            if let Some(new) = hung.transform(frame.body, rows) {
                unsafe {
                    out.write_unaligned(new);
                }
            }
        }
    }
    // Seen elsewhere (holster, back) with the hand's pose known: it was put away.
    if wrists[1].as_ref().is_some_and(live) {
        let mut hold = HOLD.lock().unwrap_or_else(|e| e.into_inner());
        if hold.is_some_and(|c| c.handle == handle && c.bones != pair) {
            *hold = None;
        }
    }
    skipped("no-live-hand-bone", raw, direct);
}
