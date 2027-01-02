//! D3D12 compute pipeline for the depth-based stereo warp (`vrstereo.hlsl`).
//!
//! Trimmed port of larp-vr's `crates/larp-gpu/src/vr/stereo.rs` and `vrstereo.hlsl`
//! (GPL-3.0-or-later, see `docs/credits.md`): depth splat, stereo warp and clear passes into the
//! OpenXR eye swapchain images. The aiming/HUD/auto-focus passes of larp-vr are left out.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::PCSTR;

const SOURCE: &str = include_str!("vrstereo.hlsl");

// 63 constants + one descriptor table use all 64 root-signature DWORDs.
const CONSTANTS: u32 = 63;
const SRVS: u32 = 9;
const UAVS: u32 = 4;
const TABLE: u32 = SRVS + UAVS;
const TABLES: u32 = 32;

pub(crate) const F_HDR: u32 = 1 << 0;
pub(crate) const F_HOLE_MIRROR: u32 = 1 << 1;
pub(crate) const F_CATMULL_ROM: u32 = 1 << 2;
pub(crate) const F_DEPTH_INVERTED: u32 = 1 << 3;
pub(crate) const F_HAS_UI: u32 = 1 << 4;
pub(crate) const F_EDGE_GUIDE: u32 = 1 << 5;
pub(crate) const F_FLAT: u32 = 1 << 6;
pub(crate) const F_OUT_LINEAR: u32 = 1 << 7;
const F_AER: u32 = 1 << 8;
const F_RETICLE: u32 = 1 << 9;
const F_HANDS: u32 = 1 << 11;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub(crate) struct StereoConstants {
    pub src_w: u32,
    pub src_h: u32,
    pub rw: u32,
    pub rh: u32,
    pub eye_w: u32,
    pub eye_h: u32,
    pub sx: f32,
    pub sy: f32,
    pub near_z: f32,
    pub k: f32,
    pub cap: f32,
    pub tw: f32,
    pub th: f32,
    pub out_l: f32,
    pub in_l: f32,
    pub top_l: f32,
    pub bot_l: f32,
    pub in_r: f32,
    pub out_r: f32,
    pub top_r: f32,
    pub bot_r: f32,
    pub rot: [f32; 9],
    pub sharp: f32,
    pub white_nits: f32,
    pub gamma_lift: f32,
    pub edge_fade: f32,
    pub roll_rad: f32,
    pub reticle_tx: f32,
    pub flags: u32,
    pub tag_hi: u32,
    pub far_z: f32,
    pub conv_px: f32,
    pub asw_l: [f32; 3],
    pub asw_stale_eye: u32,
    pub asw_r: [f32; 3],
    pub asw_qr: [f32; 4],
    pub reticle_ty: f32,
    pub clamp_tw: f32,
    pub clamp_th: f32,
    pub ui_scale: f32,
    pub aim_shift: f32,
    pub hand_r: [u32; 3],
    pub hand_l: [u32; 2],
    pub eye_half: f32,
    pub afw_baseline: f32,
}
const _: () = assert!(size_of::<StereoConstants>() == CONSTANTS as usize * 4);

struct Shared {
    root: ID3D12RootSignature,
    pso_splat: ID3D12PipelineState,
    pso_warp: ID3D12PipelineState,
    pso_clear: ID3D12PipelineState,
    views: ID3D12DescriptorHeap,
    cpu: usize,
    gpu: u64,
    step: u32,
    next: AtomicU32,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for Shared {}
unsafe impl Sync for Shared {}

fn shared(device: &ID3D12Device) -> Result<&'static Shared, String> {
    static SHARED: OnceLock<Result<Shared, String>> = OnceLock::new();
    SHARED.get_or_init(|| Shared::new(device)).as_ref().map_err(Clone::clone)
}

fn compile_shader(source: &str, entry: &str, target: &str) -> Result<Vec<u8>, String> {
    use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
    use windows::Win32::Graphics::Direct3D::ID3DBlob;
    let entry_c = std::ffi::CString::new(entry).map_err(|e| format!("{e}"))?;
    let target_c = std::ffi::CString::new(target).map_err(|e| format!("{e}"))?;
    let mut code: Option<ID3DBlob> = None;
    let mut errors: Option<ID3DBlob> = None;
    // SAFETY: the source and names live through the call; out pointers ours.
    let compiled = unsafe {
        D3DCompile(
            source.as_ptr().cast(),
            source.len(),
            windows::core::s!("victoria-vr"),
            None,
            None,
            PCSTR(entry_c.as_ptr().cast()),
            PCSTR(target_c.as_ptr().cast()),
            0,
            0,
            &mut code,
            Some(&mut errors),
        )
    };
    if let Err(e) = compiled {
        let text = errors
            .map(|b| unsafe {
                std::slice::from_raw_parts(b.GetBufferPointer().cast::<u8>(), b.GetBufferSize()).to_vec()
            })
            .map(|b| String::from_utf8_lossy(&b).into_owned())
            .unwrap_or_default();
        return Err(format!("vr stereo shader {entry} did not compile: {e}: {text}"));
    }
    let blob = code.ok_or_else(|| format!("vr stereo shader {entry}: no bytecode"))?;
    // SAFETY: the blob's own bytes.
    let bytes = unsafe {
        std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize())
    };
    Ok(bytes.to_vec())
}

fn root_param_constants(shader_register: u32, num_32bit_values: u32) -> D3D12_ROOT_PARAMETER {
    D3D12_ROOT_PARAMETER {
        ParameterType: D3D12_ROOT_PARAMETER_TYPE_32BIT_CONSTANTS,
        Anonymous: D3D12_ROOT_PARAMETER_0 {
            Constants: D3D12_ROOT_CONSTANTS {
                ShaderRegister: shader_register,
                RegisterSpace: 0,
                Num32BitValues: num_32bit_values,
            },
        },
        ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
    }
}

fn transition(
    resource: &ID3D12Resource,
    before: D3D12_RESOURCE_STATES,
    after: D3D12_RESOURCE_STATES,
) -> D3D12_RESOURCE_BARRIER {
    D3D12_RESOURCE_BARRIER {
        Type: D3D12_RESOURCE_BARRIER_TYPE_TRANSITION,
        Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
        Anonymous: D3D12_RESOURCE_BARRIER_0 {
            Transition: std::mem::ManuallyDrop::new(D3D12_RESOURCE_TRANSITION_BARRIER {
                // SAFETY: a borrowed pointer; the barrier never releases it.
                pResource: unsafe { std::mem::transmute_copy(resource) },
                Subresource: D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,
                StateBefore: before,
                StateAfter: after,
            }),
        },
    }
}

impl Shared {
    fn new(device: &ID3D12Device) -> Result<Self, String> {
        let started = std::time::Instant::now();
        let range = |kind, count, at| D3D12_DESCRIPTOR_RANGE {
            RangeType: kind,
            NumDescriptors: count,
            BaseShaderRegister: 0,
            RegisterSpace: 0,
            OffsetInDescriptorsFromTableStart: at,
        };
        let ranges = [
            range(D3D12_DESCRIPTOR_RANGE_TYPE_SRV, SRVS, 0),
            range(D3D12_DESCRIPTOR_RANGE_TYPE_UAV, UAVS, SRVS),
        ];
        let params = [
            root_param_constants(0, CONSTANTS),
            D3D12_ROOT_PARAMETER {
                ParameterType: D3D12_ROOT_PARAMETER_TYPE_DESCRIPTOR_TABLE,
                Anonymous: D3D12_ROOT_PARAMETER_0 {
                    DescriptorTable: D3D12_ROOT_DESCRIPTOR_TABLE {
                        NumDescriptorRanges: ranges.len() as u32,
                        pDescriptorRanges: ranges.as_ptr(),
                    },
                },
                ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            },
        ];
        let sampler = D3D12_STATIC_SAMPLER_DESC {
            Filter: D3D12_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressV: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            AddressW: D3D12_TEXTURE_ADDRESS_MODE_CLAMP,
            ComparisonFunc: D3D12_COMPARISON_FUNC_NEVER,
            MaxLOD: f32::MAX,
            ShaderRegister: 0,
            RegisterSpace: 0,
            ShaderVisibility: D3D12_SHADER_VISIBILITY_ALL,
            ..Default::default()
        };
        let desc = D3D12_ROOT_SIGNATURE_DESC {
            NumParameters: params.len() as u32,
            pParameters: params.as_ptr(),
            NumStaticSamplers: 1,
            pStaticSamplers: &sampler,
            Flags: D3D12_ROOT_SIGNATURE_FLAG_NONE,
        };
        let kind = D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV;
        let (root, views) = unsafe {
            let mut blob = None;
            D3D12SerializeRootSignature(&desc, D3D_ROOT_SIGNATURE_VERSION_1, &mut blob, None)
                .map_err(|e| format!("vr stereo root signature serialize failed: {e}"))?;
            let blob = blob.ok_or_else(|| "vr stereo root signature blob empty".to_string())?;
            let bytes = std::slice::from_raw_parts(blob.GetBufferPointer().cast::<u8>(), blob.GetBufferSize());
            let root: ID3D12RootSignature =
                device.CreateRootSignature(0, bytes).map_err(|e| format!("vr stereo CreateRootSignature failed: {e}"))?;
            let heap: ID3D12DescriptorHeap = device
                .CreateDescriptorHeap(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: kind,
                    NumDescriptors: TABLES * TABLE,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .map_err(|e| format!("vr stereo CreateDescriptorHeap failed: {e}"))?;
            (root, heap)
        };

        let make_pso = |bc: &[u8], label: &str| -> Result<ID3D12PipelineState, String> {
            let pso_desc = D3D12_COMPUTE_PIPELINE_STATE_DESC {
                pRootSignature: std::mem::ManuallyDrop::new(Some(root.clone())),
                CS: D3D12_SHADER_BYTECODE { pShaderBytecode: bc.as_ptr().cast(), BytecodeLength: bc.len() },
                ..Default::default()
            };
            let res = unsafe { device.CreateComputePipelineState(&pso_desc) };
            std::mem::ManuallyDrop::into_inner(pso_desc.pRootSignature);
            res.map_err(|e| format!("vr stereo PSO {label} failed: {e}"))
        };

        let splat = compile_shader(SOURCE, "CS_Splat", "cs_5_1")?;
        let warp = compile_shader(SOURCE, "CS_Warp", "cs_5_1")?;
        let clear = compile_shader(SOURCE, "CS_Clear", "cs_5_1")?;
        tracing::info!(ms = started.elapsed().as_millis() as u64, "vr: stereo shaders compiled");
        let pso_splat = make_pso(&splat, "CS_Splat")?;
        let pso_warp = make_pso(&warp, "CS_Warp")?;
        let pso_clear = make_pso(&clear, "CS_Clear")?;

        let (cpu, gpu, step) = unsafe {
            (
                views.GetCPUDescriptorHandleForHeapStart().ptr,
                views.GetGPUDescriptorHandleForHeapStart().ptr,
                device.GetDescriptorHandleIncrementSize(kind),
            )
        };
        Ok(Self { root, pso_splat, pso_warp, pso_clear, views, cpu, gpu, step, next: AtomicU32::new(0) })
    }

    fn alloc_table(&self) -> (usize, u64) {
        let idx = self.next.fetch_add(1, Relaxed) % TABLES;
        let off = idx as usize * TABLE as usize * self.step as usize;
        (self.cpu + off, self.gpu + off as u64)
    }
}

/// Depth SRV format compatible with a depth texture's underlying format.
pub(crate) fn depth_srv_format(fmt: DXGI_FORMAT) -> DXGI_FORMAT {
    match fmt {
        DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32_TYPELESS | DXGI_FORMAT_R32_FLOAT => DXGI_FORMAT_R32_FLOAT,
        DXGI_FORMAT_D32_FLOAT_S8X24_UINT | DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS => {
            DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
        }
        DXGI_FORMAT_D24_UNORM_S8_UINT | DXGI_FORMAT_R24G8_TYPELESS | DXGI_FORMAT_R24_UNORM_X8_TYPELESS => {
            DXGI_FORMAT_R24_UNORM_X8_TYPELESS
        }
        DXGI_FORMAT_D16_UNORM | DXGI_FORMAT_R16_TYPELESS | DXGI_FORMAT_R16_UNORM => DXGI_FORMAT_R16_UNORM,
        other => other,
    }
}

/// Color SRV format (converting typeless to UNORM where needed).
pub(crate) fn color_srv_format(fmt: DXGI_FORMAT) -> DXGI_FORMAT {
    match fmt {
        DXGI_FORMAT_R8G8B8A8_TYPELESS => DXGI_FORMAT_R8G8B8A8_UNORM,
        DXGI_FORMAT_B8G8R8A8_TYPELESS => DXGI_FORMAT_B8G8R8A8_UNORM,
        DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
        DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
        other => other,
    }
}

pub(crate) fn create_default_resource(
    device: &ID3D12Device,
    desc: &D3D12_RESOURCE_DESC,
    state: D3D12_RESOURCE_STATES,
) -> Result<ID3D12Resource, String> {
    let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
    let mut out: Option<ID3D12Resource> = None;
    unsafe { device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, desc, state, None, &mut out) }
        .map_err(|e| format!("vr stereo CreateCommittedResource failed: {e}"))?;
    out.ok_or_else(|| "vr stereo CreateCommittedResource returned None".to_string())
}

/// Per-session GPU working resources for stereo warping (`dmap`, `land`, cached eye UAVs).
pub(crate) struct StereoResources {
    pub eye_w: u32,
    pub eye_h: u32,
    pub rw: u32,
    pub rh: u32,
    dmap: ID3D12Resource,
    land: ID3D12Resource,
    land_elems: u32,
    splat_allocated: bool,
    dummy_tex: ID3D12Resource,
    /// Persistent UAV eye textures (resting in `COPY_SOURCE`), reused while the constants repeat.
    cache_eyes: [ID3D12Resource; 2],
    tag: u16,
    needs_clear: bool,
    last_splat_key: Option<(u64, u32, u32, u32, u32, u32, u32, u32, u32)>,
    last_warp_key: Option<(u64, u64, [u32; CONSTANTS as usize])>,
}

// SAFETY: D3D12 objects are free-threaded.
unsafe impl Send for StereoResources {}

impl StereoResources {
    pub(crate) fn new(
        device: &ID3D12Device,
        eye_w: u32,
        eye_h: u32,
        rw: u32,
        rh: u32,
        eye_format: DXGI_FORMAT,
    ) -> Result<Self, String> {
        let dmap = create_default_resource(
            device,
            &D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: 1,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT_R32_FLOAT,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                ..Default::default()
            },
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
        )?;

        let land_elems = 4u32;
        let land = create_default_resource(
            device,
            &D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                Width: land_elems as u64 * 4,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT_UNKNOWN,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                ..Default::default()
            },
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
        )?;

        let dummy_tex = create_default_resource(
            device,
            &D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: 1,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Flags: D3D12_RESOURCE_FLAG_NONE,
                ..Default::default()
            },
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
        )?;

        let uav_fmt = match eye_format {
            DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => DXGI_FORMAT_R8G8B8A8_UNORM,
            DXGI_FORMAT_B8G8R8A8_TYPELESS | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => DXGI_FORMAT_B8G8R8A8_UNORM,
            DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
            DXGI_FORMAT_R16G16B16A16_TYPELESS => DXGI_FORMAT_R16G16B16A16_FLOAT,
            other => other,
        };
        let make_eye = || {
            create_default_resource(
                device,
                &D3D12_RESOURCE_DESC {
                    Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                    Width: eye_w as u64,
                    Height: eye_h,
                    DepthOrArraySize: 1,
                    MipLevels: 1,
                    Format: uav_fmt,
                    SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                    Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                    ..Default::default()
                },
                D3D12_RESOURCE_STATE_COPY_SOURCE,
            )
        };
        let cache_eyes = [make_eye()?, make_eye()?];

        Ok(Self {
            eye_w: eye_w.max(1),
            eye_h: eye_h.max(1),
            rw: rw.max(1),
            rh: rh.max(1),
            dmap,
            land,
            land_elems,
            splat_allocated: false,
            dummy_tex,
            cache_eyes,
            tag: 1,
            needs_clear: false,
            last_splat_key: None,
            last_warp_key: None,
        })
    }

    fn ensure_splat_resources(&mut self, device: &ID3D12Device) -> Result<(), String> {
        if self.splat_allocated {
            return Ok(());
        }
        let dmap = create_default_resource(
            device,
            &D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_TEXTURE2D,
                Width: self.rw as u64,
                Height: self.rh,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT_R32_FLOAT,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                ..Default::default()
            },
            D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
        )?;
        let land_elems = 2u32 * self.eye_w * self.eye_h + 4;
        let land = create_default_resource(
            device,
            &D3D12_RESOURCE_DESC {
                Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
                Width: land_elems as u64 * 4,
                Height: 1,
                DepthOrArraySize: 1,
                MipLevels: 1,
                Format: DXGI_FORMAT_UNKNOWN,
                SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
                Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                Flags: D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS,
                ..Default::default()
            },
            D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
        )?;
        self.dmap = dmap;
        self.land = land;
        self.land_elems = land_elems;
        self.splat_allocated = true;
        self.needs_clear = true;
        self.last_splat_key = None;
        Ok(())
    }

    /// Records the stereo warp into `list` (one `CS_Splat` per changed depth frame, `CS_Warp` into
    /// the cached eye textures, then a copy into the OpenXR eye swapchain images).
    /// `src_color` and `depth` (if `Some`) must be in `NON_PIXEL_SHADER_RESOURCE` state.
    /// `xr_eyes` are the OpenXR swapchain images; before entry and on return they are treated as
    /// `RENDER_TARGET` (as larp-vr does).
    pub(crate) fn record(
        &mut self,
        device: &ID3D12Device,
        list: &ID3D12GraphicsCommandList,
        src_color: &ID3D12Resource,
        depth: Option<&ID3D12Resource>,
        xr_eyes: [&ID3D12Resource; 2],
        mut constants: StereoConstants,
        frame_id: u64,
        depth_seq: u64,
    ) -> Result<bool, String> {
        // Compute bit-exact constant snapshot (ignoring `tag_hi`) for full-warp cache check.
        constants.tag_hi = 0;
        let mut const_words = [0u32; CONSTANTS as usize];
        // SAFETY: `StereoConstants` is `#[repr(C)]`, 63 words, checked above.
        unsafe {
            std::ptr::copy_nonoverlapping(
                std::ptr::from_ref(&constants).cast::<u32>(),
                const_words.as_mut_ptr(),
                CONSTANTS as usize,
            );
        }
        let warp_key = (frame_id, depth_seq, const_words);
        if frame_id != 0 && self.last_warp_key.as_ref() == Some(&warp_key) {
            let [cl, cr] = &self.cache_eyes;
            // SAFETY: a live command list and live resources.
            unsafe {
                list.ResourceBarrier(&[
                    transition(xr_eyes[0], D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_DEST),
                    transition(xr_eyes[1], D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_DEST),
                ]);
                list.CopyResource(xr_eyes[0], cl);
                list.CopyResource(xr_eyes[1], cr);
                list.ResourceBarrier(&[
                    transition(xr_eyes[0], D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_RENDER_TARGET),
                    transition(xr_eyes[1], D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_RENDER_TARGET),
                ]);
            }
            return Ok(true);
        }

        let sh = shared(device)?;

        let want_splat = (constants.flags & (F_FLAT | F_AER)) == 0 && constants.k > 0.0 && depth.is_some();
        if want_splat && !self.splat_allocated {
            self.ensure_splat_resources(device)?;
        }
        let splat_key = (
            depth_seq,
            constants.rw,
            constants.rh,
            constants.k.to_bits(),
            constants.cap.to_bits(),
            constants.near_z.to_bits(),
            constants.far_z.to_bits(),
            constants.flags & (F_DEPTH_INVERTED | F_FLAT | F_AER),
            constants.aim_shift.to_bits(),
        );
        let run_splat = want_splat && (depth_seq == 0 || self.last_splat_key != Some(splat_key));
        if run_splat {
            // Advance the 16-bit pair tag only when re-splatting `land`; clear `land` on wrap.
            self.tag = self.tag.wrapping_add(1);
            if self.tag == 0 {
                self.tag = 1;
                self.needs_clear = true;
            }
            self.last_splat_key = Some(splat_key);
        }
        constants.tag_hi = (self.tag as u32) << 16;
        let _ = (F_HDR, F_HAS_UI, F_HANDS, F_RETICLE);

        let (cpu_base, gpu_base) = sh.alloc_table();
        let slot = |i: u32| D3D12_CPU_DESCRIPTOR_HANDLE { ptr: cpu_base + (i * sh.step) as usize };

        let src_desc = unsafe { src_color.GetDesc() };
        let src_srv = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: color_srv_format(src_desc.Format),
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
            },
        };
        let depth_res = depth.unwrap_or(&self.dummy_tex);
        let depth_desc = unsafe { depth_res.GetDesc() };
        let depth_srv = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: if depth.is_some() { depth_srv_format(depth_desc.Format) } else { DXGI_FORMAT_R8G8B8A8_UNORM },
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
            },
        };
        let dummy_srv = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R8G8B8A8_UNORM,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
            },
        };
        let dmap_srv_desc = D3D12_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_R32_FLOAT,
            ViewDimension: D3D12_SRV_DIMENSION_TEXTURE2D,
            Shader4ComponentMapping: D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING,
            Anonymous: D3D12_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D12_TEX2D_SRV { MipLevels: 1, ..Default::default() },
            },
        };
        // SAFETY: plain SRV creates on a live device; all resources live through the list.
        unsafe {
            device.CreateShaderResourceView(src_color, Some(&src_srv), slot(0));
            device.CreateShaderResourceView(depth_res, Some(&depth_srv), slot(1));
            device.CreateShaderResourceView(&self.dummy_tex, Some(&dummy_srv), slot(2));
            device.CreateShaderResourceView(&self.dmap, Some(&dmap_srv_desc), slot(3));
            device.CreateShaderResourceView(src_color, Some(&src_srv), slot(4));
            device.CreateShaderResourceView(&self.dummy_tex, Some(&dummy_srv), slot(5));
            device.CreateShaderResourceView(&self.dummy_tex, Some(&dummy_srv), slot(6));
            device.CreateShaderResourceView(src_color, Some(&src_srv), slot(7));
            device.CreateShaderResourceView(src_color, Some(&src_srv), slot(8));
        }

        let dmap_uav_desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_R32_FLOAT,
            ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV::default() },
        };
        let land_uav_desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
            Format: DXGI_FORMAT_UNKNOWN,
            ViewDimension: D3D12_UAV_DIMENSION_BUFFER,
            Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 {
                Buffer: D3D12_BUFFER_UAV {
                    FirstElement: 0,
                    NumElements: self.land_elems,
                    StructureByteStride: 4,
                    ..Default::default()
                },
            },
        };
        // SAFETY: plain UAV creates.
        unsafe {
            device.CreateUnorderedAccessView(&self.dmap, None, Some(&dmap_uav_desc), slot(SRVS));
            device.CreateUnorderedAccessView(&self.land, None, Some(&land_uav_desc), slot(SRVS + 1));
        }
        let [cl, cr] = &self.cache_eyes;
        for (i, eye_res) in [cl, cr].iter().enumerate() {
            let desc = unsafe { eye_res.GetDesc() };
            let uav_fmt = match desc.Format {
                DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => DXGI_FORMAT_R8G8B8A8_UNORM,
                DXGI_FORMAT_R10G10B10A2_TYPELESS => DXGI_FORMAT_R10G10B10A2_UNORM,
                other => other,
            };
            let eye_uav_desc = D3D12_UNORDERED_ACCESS_VIEW_DESC {
                Format: uav_fmt,
                ViewDimension: D3D12_UAV_DIMENSION_TEXTURE2D,
                Anonymous: D3D12_UNORDERED_ACCESS_VIEW_DESC_0 { Texture2D: D3D12_TEX2D_UAV::default() },
            };
            unsafe { device.CreateUnorderedAccessView(*eye_res, None, Some(&eye_uav_desc), slot(SRVS + 2 + i as u32)) };
        }

        let uav_barrier = || D3D12_RESOURCE_BARRIER {
            Type: D3D12_RESOURCE_BARRIER_TYPE_UAV,
            Flags: D3D12_RESOURCE_BARRIER_FLAG_NONE,
            Anonymous: D3D12_RESOURCE_BARRIER_0 {
                UAV: std::mem::ManuallyDrop::new(D3D12_RESOURCE_UAV_BARRIER {
                    pResource: std::mem::ManuallyDrop::new(None),
                }),
            },
        };

        // SAFETY: a live list; descriptors and resources stay live for the list.
        unsafe {
            list.SetDescriptorHeaps(&[Some(sh.views.clone())]);
            list.SetComputeRootSignature(&sh.root);
            list.SetComputeRoot32BitConstants(0, CONSTANTS, std::ptr::from_ref(&constants).cast(), 0);
            list.SetComputeRootDescriptorTable(1, D3D12_GPU_DESCRIPTOR_HANDLE { ptr: gpu_base });

            if self.splat_allocated && self.needs_clear {
                self.needs_clear = false;
                list.SetPipelineState(&sh.pso_clear);
                list.Dispatch((2 * self.eye_w).div_ceil(8), self.eye_h.div_ceil(8), 1);
                list.ResourceBarrier(&[uav_barrier()]);
            }

            if run_splat {
                list.ResourceBarrier(&[transition(
                    &self.dmap,
                    D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                )]);
                list.SetPipelineState(&sh.pso_splat);
                list.Dispatch(constants.rw.div_ceil(8), constants.rh.div_ceil(8), 1);
                list.ResourceBarrier(&[
                    transition(
                        &self.dmap,
                        D3D12_RESOURCE_STATE_UNORDERED_ACCESS,
                        D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE,
                    ),
                    uav_barrier(),
                ]);
            }

            list.ResourceBarrier(&[
                transition(cl, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
                transition(cr, D3D12_RESOURCE_STATE_COPY_SOURCE, D3D12_RESOURCE_STATE_UNORDERED_ACCESS),
            ]);
            list.SetPipelineState(&sh.pso_warp);
            list.Dispatch((2 * self.eye_w).div_ceil(8), self.eye_h.div_ceil(8), 1);
            list.ResourceBarrier(&[
                transition(cl, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE),
                transition(cr, D3D12_RESOURCE_STATE_UNORDERED_ACCESS, D3D12_RESOURCE_STATE_COPY_SOURCE),
                transition(xr_eyes[0], D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_DEST),
                transition(xr_eyes[1], D3D12_RESOURCE_STATE_RENDER_TARGET, D3D12_RESOURCE_STATE_COPY_DEST),
            ]);
            list.CopyResource(xr_eyes[0], cl);
            list.CopyResource(xr_eyes[1], cr);
            list.ResourceBarrier(&[
                transition(xr_eyes[0], D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_RENDER_TARGET),
                transition(xr_eyes[1], D3D12_RESOURCE_STATE_COPY_DEST, D3D12_RESOURCE_STATE_RENDER_TARGET),
            ]);
        }
        self.last_warp_key = Some(warp_key);
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constants_have_the_shader_s_size() {
        assert_eq!(size_of::<StereoConstants>(), 63 * 4);
    }

    #[test]
    fn vrstereo_shader_compiles() {
        for entry in ["CS_Splat", "CS_Warp", "CS_Clear"] {
            let bc = compile_shader(SOURCE, entry, "cs_5_1").unwrap_or_else(|e| panic!("{e}"));
            assert!(!bc.is_empty(), "{entry}");
        }
    }
}
