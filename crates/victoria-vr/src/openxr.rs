//! Dynamic OpenXR 1.0 + `XR_KHR_D3D12_enable` loader and session driver.
//!
//! Trimmed port of larp-vr's `crates/larp-gpu/src/vr/openxr.rs` (GPL-3.0-or-later, see `docs/credits.md`):
//! the loader, instance, D3D12 session, LOCAL and VIEW reference spaces, event state machine, stereo
//! eye swapchains, `xrLocateViews`, projection layer and the head-locked quad swapchain (Native) stay.
//! Controller sticks, triggers, buttons and 6DoF grip poses come from an OpenXR action set
//! (`poll_controllers`); haptics and eye gaze are left out.
//!
//! Nothing of OpenXR is statically linked: `openxr_loader.dll` is loaded at runtime
//! (from `VICKI_VR_OPENXR_LOADER`, beside the executable, the system search path, or SteamVR's
//! default install directory). When `VICKI_VR` is off, nothing here runs.

#![allow(non_camel_case_types, non_snake_case, dead_code)]

use std::ffi::{CStr, CString, OsStr, c_char, c_void};
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::ptr;

use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL;
use windows::Win32::Graphics::Direct3D12::{ID3D12CommandQueue, ID3D12Device, ID3D12Resource};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_FORMAT_R10G10B10A2_UNORM};
use windows::core::Interface;
use windows_sys::Win32::Foundation::{FreeLibrary, HMODULE, LUID};
use windows_sys::Win32::System::LibraryLoader::{GetModuleFileNameW, GetProcAddress, LoadLibraryW};

// ---------------------------------------------------------------------------
// OpenXR 1.0 C ABI types and constants
// ---------------------------------------------------------------------------

pub type XrResult = i32;
pub type XrFlags64 = u64;
pub type XrTime = i64;
pub type XrDuration = i64;
pub type XrBool32 = u32;
pub type XrInstance = u64;
pub type XrSystemId = u64;
pub type XrSession = u64;
pub type XrSpace = u64;
pub type XrSwapchain = u64;
pub type XrActionSet = u64;
pub type XrAction = u64;
pub type XrPath = u64;
pub const XR_NULL_PATH: XrPath = 0;

pub const XR_NULL_HANDLE: u64 = 0;
pub const XR_NULL_SYSTEM_ID: u64 = 0;
pub const XR_FALSE: XrBool32 = 0;
pub const XR_INFINITE_DURATION: XrDuration = 0x7fff_ffff_ffff_ffff;

pub const XR_SUCCESS: XrResult = 0;

#[inline]
pub fn xr_succeeded(r: XrResult) -> bool {
    r >= 0
}

pub const fn xr_make_version(major: u16, minor: u16, patch: u32) -> u64 {
    ((major as u64 & 0xffff) << 48) | ((minor as u64 & 0xffff) << 32) | (patch as u64 & 0xffff_ffff)
}

pub const XR_CURRENT_API_VERSION: u64 = xr_make_version(1, 0, 34);

// XrStructureType values (Khronos OpenXR 1.0 spec)
const XR_TYPE_INSTANCE_CREATE_INFO: i32 = 3;
const XR_TYPE_SYSTEM_GET_INFO: i32 = 4;
const XR_TYPE_SESSION_CREATE_INFO: i32 = 8;
const XR_TYPE_SWAPCHAIN_CREATE_INFO: i32 = 9;
const XR_TYPE_SESSION_BEGIN_INFO: i32 = 10;
const XR_TYPE_FRAME_END_INFO: i32 = 12;
const XR_TYPE_EVENT_DATA_BUFFER: i32 = 16;
const XR_TYPE_EVENT_DATA_INSTANCE_LOSS_PENDING: i32 = 17;
const XR_TYPE_EVENT_DATA_SESSION_STATE_CHANGED: i32 = 18;
const XR_TYPE_FRAME_WAIT_INFO: i32 = 33;
const XR_TYPE_REFERENCE_SPACE_CREATE_INFO: i32 = 37;
const XR_TYPE_FRAME_STATE: i32 = 44;
const XR_TYPE_FRAME_BEGIN_INFO: i32 = 46;
const XR_TYPE_SWAPCHAIN_IMAGE_ACQUIRE_INFO: i32 = 55;
const XR_TYPE_SWAPCHAIN_IMAGE_WAIT_INFO: i32 = 56;
const XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO: i32 = 57;
const XR_TYPE_COMPOSITION_LAYER_QUAD: i32 = 36;
const XR_TYPE_VIEW_LOCATE_INFO: i32 = 6;
const XR_TYPE_VIEW: i32 = 7;
const XR_TYPE_VIEW_STATE: i32 = 11;
const XR_TYPE_COMPOSITION_LAYER_PROJECTION: i32 = 35;
const XR_TYPE_VIEW_CONFIGURATION_VIEW: i32 = 41;
const XR_TYPE_COMPOSITION_LAYER_PROJECTION_VIEW: i32 = 48;

// XR_KHR_D3D12_enable structure types
const XR_TYPE_GRAPHICS_BINDING_D3D12_KHR: i32 = 1000028000;
const XR_TYPE_SWAPCHAIN_IMAGE_D3D12_KHR: i32 = 1000028001;
const XR_TYPE_GRAPHICS_REQUIREMENTS_D3D12_KHR: i32 = 1000028002;

// Enums
const XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY: i32 = 1;
const XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO: i32 = 2;
const XR_REFERENCE_SPACE_TYPE_VIEW: i32 = 1;
const XR_REFERENCE_SPACE_TYPE_LOCAL: i32 = 2;
const XR_VIEW_STATE_ORIENTATION_VALID_BIT: XrFlags64 = 0x0000_0001;
const XR_VIEW_STATE_POSITION_VALID_BIT: XrFlags64 = 0x0000_0002;
const XR_ENVIRONMENT_BLEND_MODE_OPAQUE: i32 = 1;
const XR_EYE_VISIBILITY_BOTH: i32 = 0;

const XR_SESSION_STATE_UNKNOWN: i32 = 0;
const XR_SESSION_STATE_READY: i32 = 2;
const XR_SESSION_STATE_FOCUSED: i32 = 5;
const XR_SESSION_STATE_STOPPING: i32 = 6;
const XR_SESSION_STATE_LOSS_PENDING: i32 = 7;
const XR_SESSION_STATE_EXITING: i32 = 8;

// Action, binding and space-location structures (OpenXR 1.0).
const XR_TYPE_ACTION_STATE_BOOLEAN: i32 = 23;
const XR_TYPE_ACTION_STATE_FLOAT: i32 = 24;
const XR_TYPE_ACTION_STATE_VECTOR2F: i32 = 25;
const XR_TYPE_ACTION_SET_CREATE_INFO: i32 = 28;
const XR_TYPE_ACTION_CREATE_INFO: i32 = 29;
const XR_TYPE_ACTION_SPACE_CREATE_INFO: i32 = 38;
const XR_TYPE_SPACE_LOCATION: i32 = 42;
const XR_TYPE_INTERACTION_PROFILE_SUGGESTED_BINDING: i32 = 51;
const XR_TYPE_ACTION_STATE_GET_INFO: i32 = 58;
const XR_TYPE_SESSION_ACTION_SETS_ATTACH_INFO: i32 = 60;
const XR_TYPE_ACTIONS_SYNC_INFO: i32 = 61;
const XR_ACTION_TYPE_BOOLEAN_INPUT: i32 = 1;
const XR_ACTION_TYPE_FLOAT_INPUT: i32 = 2;
const XR_ACTION_TYPE_VECTOR2F_INPUT: i32 = 3;
const XR_ACTION_TYPE_POSE_INPUT: i32 = 4;
const XR_SPACE_LOCATION_ORIENTATION_VALID_BIT: XrFlags64 = 0x0000_0001;
const XR_SPACE_LOCATION_POSITION_VALID_BIT: XrFlags64 = 0x0000_0002;

const XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT: XrFlags64 = 0x0000_0001;
const XR_SWAPCHAIN_USAGE_SAMPLED_BIT: XrFlags64 = 0x0000_0020;
const XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT: XrFlags64 = 0x0000_0010;

const QUAD_DISTANCE_M: f32 = 1.35;
const QUAD_WIDTH_M: f32 = 1.45;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct XrQuaternionf {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl XrQuaternionf {
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct XrVector3f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct XrPosef {
    pub orientation: XrQuaternionf,
    pub position: XrVector3f,
}

impl XrPosef {
    pub const IDENTITY: Self = Self {
        orientation: XrQuaternionf::IDENTITY,
        position: XrVector3f { x: 0.0, y: 0.0, z: 0.0 },
    };
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct XrFovf {
    pub angleLeft: f32,
    pub angleRight: f32,
    pub angleUp: f32,
    pub angleDown: f32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct XrOffset2Di {
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct XrExtent2Di {
    width: i32,
    height: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct XrRect2Di {
    offset: XrOffset2Di,
    extent: XrExtent2Di,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct XrExtent2Df {
    width: f32,
    height: f32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XrApplicationInfo {
    applicationName: [c_char; 128],
    applicationVersion: u32,
    engineName: [c_char; 128],
    engineVersion: u32,
    apiVersion: u64,
}

#[repr(C)]
struct XrInstanceCreateInfo {
    ty: i32,
    next: *const c_void,
    createFlags: XrFlags64,
    applicationInfo: XrApplicationInfo,
    enabledApiLayerCount: u32,
    enabledApiLayerNames: *const *const c_char,
    enabledExtensionCount: u32,
    enabledExtensionNames: *const *const c_char,
}

#[repr(C)]
struct XrSystemGetInfo {
    ty: i32,
    next: *const c_void,
    formFactor: i32,
}

#[repr(C)]
struct XrGraphicsRequirementsD3D12KHR {
    ty: i32,
    next: *mut c_void,
    adapterLuid: LUID,
    minFeatureLevel: D3D_FEATURE_LEVEL,
}

#[repr(C)]
struct XrGraphicsBindingD3D12KHR {
    ty: i32,
    next: *const c_void,
    device: *mut c_void,
    queue: *mut c_void,
}

#[repr(C)]
struct XrSessionCreateInfo {
    ty: i32,
    next: *const c_void,
    createFlags: XrFlags64,
    systemId: XrSystemId,
}

#[repr(C)]
struct XrReferenceSpaceCreateInfo {
    ty: i32,
    next: *const c_void,
    referenceSpaceType: i32,
    poseInReferenceSpace: XrPosef,
}

#[repr(C)]
struct XrSwapchainCreateInfo {
    ty: i32,
    next: *const c_void,
    createFlags: XrFlags64,
    usageFlags: XrFlags64,
    format: i64,
    sampleCount: u32,
    width: u32,
    height: u32,
    faceCount: u32,
    arraySize: u32,
    mipCount: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XrSwapchainImageD3D12KHR {
    ty: i32,
    next: *mut c_void,
    texture: *mut c_void,
}

#[repr(C)]
struct XrEventDataBuffer {
    ty: i32,
    next: *const c_void,
    varying: [u8; 4000],
}

#[repr(C)]
struct XrEventDataSessionStateChanged {
    ty: i32,
    next: *const c_void,
    session: XrSession,
    state: i32,
    time: XrTime,
}

#[repr(C)]
struct XrSessionBeginInfo {
    ty: i32,
    next: *const c_void,
    primaryViewConfigurationType: i32,
}

#[repr(C)]
struct XrFrameWaitInfo {
    ty: i32,
    next: *const c_void,
}

#[repr(C)]
struct XrFrameState {
    ty: i32,
    next: *mut c_void,
    predictedDisplayTime: XrTime,
    predictedDisplayPeriod: XrDuration,
    shouldRender: XrBool32,
}

#[repr(C)]
struct XrFrameBeginInfo {
    ty: i32,
    next: *const c_void,
}

#[repr(C)]
struct XrSwapchainImageAcquireInfo {
    ty: i32,
    next: *const c_void,
}

#[repr(C)]
struct XrSwapchainImageWaitInfo {
    ty: i32,
    next: *const c_void,
    timeout: XrDuration,
}

#[repr(C)]
struct XrSwapchainImageReleaseInfo {
    ty: i32,
    next: *const c_void,
}

#[repr(C)]
struct XrSwapchainSubImage {
    swapchain: XrSwapchain,
    imageRect: XrRect2Di,
    imageArrayIndex: u32,
}

#[repr(C)]
struct XrCompositionLayerBaseHeader {
    ty: i32,
    next: *const c_void,
    layerFlags: XrFlags64,
    space: XrSpace,
}

#[repr(C)]
struct XrCompositionLayerQuad {
    ty: i32,
    next: *const c_void,
    layerFlags: XrFlags64,
    space: XrSpace,
    eyeVisibility: i32,
    subImage: XrSwapchainSubImage,
    pose: XrPosef,
    size: XrExtent2Df,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XrViewConfigurationView {
    ty: i32,
    next: *mut c_void,
    recommendedImageRectWidth: u32,
    maxImageRectWidth: u32,
    recommendedImageRectHeight: u32,
    maxImageRectHeight: u32,
    recommendedSwapchainSampleCount: u32,
    maxSwapchainSampleCount: u32,
}

#[repr(C)]
struct XrViewLocateInfo {
    ty: i32,
    next: *const c_void,
    viewConfigurationType: i32,
    displayTime: XrTime,
    space: XrSpace,
}

#[repr(C)]
struct XrViewState {
    ty: i32,
    next: *mut c_void,
    viewStateFlags: XrFlags64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct XrView {
    pub ty: i32,
    pub next: *mut c_void,
    pub pose: XrPosef,
    pub fov: XrFovf,
}

impl Default for XrView {
    fn default() -> Self {
        Self { ty: XR_TYPE_VIEW, next: ptr::null_mut(), pose: XrPosef::IDENTITY, fov: XrFovf::default() }
    }
}

#[repr(C)]
struct XrCompositionLayerProjectionView {
    ty: i32,
    next: *const c_void,
    pose: XrPosef,
    fov: XrFovf,
    subImage: XrSwapchainSubImage,
}

#[repr(C)]
struct XrCompositionLayerProjection {
    ty: i32,
    next: *const c_void,
    layerFlags: XrFlags64,
    space: XrSpace,
    viewCount: u32,
    views: *const XrCompositionLayerProjectionView,
}

#[repr(C)]
struct XrFrameEndInfo {
    ty: i32,
    next: *const c_void,
    displayTime: XrTime,
    environmentBlendMode: i32,
    layerCount: u32,
    layers: *const *const XrCompositionLayerBaseHeader,
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct XrVector2f {
    x: f32,
    y: f32,
}

#[repr(C)]
struct XrActionSetCreateInfo {
    ty: i32,
    next: *const c_void,
    actionSetName: [c_char; 64],
    localizedActionSetName: [c_char; 128],
    priority: u32,
}

#[repr(C)]
struct XrActionCreateInfo {
    ty: i32,
    next: *const c_void,
    actionName: [c_char; 64],
    actionType: i32,
    countSubactionPaths: u32,
    subactionPaths: *const XrPath,
    localizedActionName: [c_char; 128],
}

#[repr(C)]
#[derive(Clone, Copy)]
struct XrActionSuggestedBinding {
    action: XrAction,
    binding: XrPath,
}

#[repr(C)]
struct XrInteractionProfileSuggestedBinding {
    ty: i32,
    next: *const c_void,
    interactionProfile: XrPath,
    countSuggestedBindings: u32,
    suggestedBindings: *const XrActionSuggestedBinding,
}

#[repr(C)]
struct XrSessionActionSetsAttachInfo {
    ty: i32,
    next: *const c_void,
    countActionSets: u32,
    actionSets: *const XrActionSet,
}

#[repr(C)]
struct XrActiveActionSet {
    actionSet: XrActionSet,
    subactionPath: XrPath,
}

#[repr(C)]
struct XrActionsSyncInfo {
    ty: i32,
    next: *const c_void,
    countActiveActionSets: u32,
    activeActionSets: *const XrActiveActionSet,
}

#[repr(C)]
struct XrActionStateGetInfo {
    ty: i32,
    next: *const c_void,
    action: XrAction,
    subactionPath: XrPath,
}

#[repr(C)]
struct XrActionStateBoolean {
    ty: i32,
    next: *mut c_void,
    currentState: XrBool32,
    changedSinceLastSync: XrBool32,
    lastChangeTime: XrTime,
    isActive: XrBool32,
}

#[repr(C)]
struct XrActionStateFloat {
    ty: i32,
    next: *mut c_void,
    currentState: f32,
    changedSinceLastSync: XrBool32,
    lastChangeTime: XrTime,
    isActive: XrBool32,
}

#[repr(C)]
struct XrActionStateVector2f {
    ty: i32,
    next: *mut c_void,
    currentState: XrVector2f,
    changedSinceLastSync: XrBool32,
    lastChangeTime: XrTime,
    isActive: XrBool32,
}

#[repr(C)]
struct XrActionSpaceCreateInfo {
    ty: i32,
    next: *const c_void,
    action: XrAction,
    subactionPath: XrPath,
    poseInActionSpace: XrPosef,
}

#[repr(C)]
struct XrSpaceLocation {
    ty: i32,
    next: *mut c_void,
    locationFlags: XrFlags64,
    pose: XrPosef,
}

// Function pointer typedefs
type PfnVoid = unsafe extern "system" fn();
pub(super) type PfnGetInstanceProcAddr =
    unsafe extern "system" fn(XrInstance, *const c_char, *mut Option<PfnVoid>) -> XrResult;
type PfnCreateInstance = unsafe extern "system" fn(*const XrInstanceCreateInfo, *mut XrInstance) -> XrResult;
type PfnDestroyInstance = unsafe extern "system" fn(XrInstance) -> XrResult;
type PfnGetSystem = unsafe extern "system" fn(XrInstance, *const XrSystemGetInfo, *mut XrSystemId) -> XrResult;
type PfnGetD3D12GraphicsRequirementsKHR =
    unsafe extern "system" fn(XrInstance, XrSystemId, *mut XrGraphicsRequirementsD3D12KHR) -> XrResult;
type PfnCreateSession = unsafe extern "system" fn(XrInstance, *const XrSessionCreateInfo, *mut XrSession) -> XrResult;
type PfnDestroySession = unsafe extern "system" fn(XrSession) -> XrResult;
type PfnCreateReferenceSpace =
    unsafe extern "system" fn(XrSession, *const XrReferenceSpaceCreateInfo, *mut XrSpace) -> XrResult;
type PfnDestroySpace = unsafe extern "system" fn(XrSpace) -> XrResult;
type PfnEnumerateViewConfigurationViews =
    unsafe extern "system" fn(XrInstance, XrSystemId, i32, u32, *mut u32, *mut XrViewConfigurationView) -> XrResult;
type PfnLocateViews =
    unsafe extern "system" fn(XrSession, *const XrViewLocateInfo, *mut XrViewState, u32, *mut u32, *mut XrView) -> XrResult;
type PfnEnumerateSwapchainFormats = unsafe extern "system" fn(XrSession, u32, *mut u32, *mut i64) -> XrResult;
type PfnCreateSwapchain = unsafe extern "system" fn(XrSession, *const XrSwapchainCreateInfo, *mut XrSwapchain) -> XrResult;
type PfnDestroySwapchain = unsafe extern "system" fn(XrSwapchain) -> XrResult;
type PfnEnumerateSwapchainImages =
    unsafe extern "system" fn(XrSwapchain, u32, *mut u32, *mut XrSwapchainImageD3D12KHR) -> XrResult;
type PfnPollEvent = unsafe extern "system" fn(XrInstance, *mut XrEventDataBuffer) -> XrResult;
type PfnBeginSession = unsafe extern "system" fn(XrSession, *const XrSessionBeginInfo) -> XrResult;
type PfnEndSession = unsafe extern "system" fn(XrSession) -> XrResult;
type PfnWaitFrame = unsafe extern "system" fn(XrSession, *const XrFrameWaitInfo, *mut XrFrameState) -> XrResult;
type PfnBeginFrame = unsafe extern "system" fn(XrSession, *const XrFrameBeginInfo) -> XrResult;
type PfnEndFrame = unsafe extern "system" fn(XrSession, *const XrFrameEndInfo) -> XrResult;
type PfnAcquireSwapchainImage =
    unsafe extern "system" fn(XrSwapchain, *const XrSwapchainImageAcquireInfo, *mut u32) -> XrResult;
type PfnWaitSwapchainImage = unsafe extern "system" fn(XrSwapchain, *const XrSwapchainImageWaitInfo) -> XrResult;
type PfnReleaseSwapchainImage =
    unsafe extern "system" fn(XrSwapchain, *const XrSwapchainImageReleaseInfo) -> XrResult;
type PfnStringToPath = unsafe extern "system" fn(XrInstance, *const c_char, *mut XrPath) -> XrResult;
type PfnCreateActionSet = unsafe extern "system" fn(XrInstance, *const XrActionSetCreateInfo, *mut XrActionSet) -> XrResult;
type PfnDestroyActionSet = unsafe extern "system" fn(XrActionSet) -> XrResult;
type PfnCreateAction = unsafe extern "system" fn(XrActionSet, *const XrActionCreateInfo, *mut XrAction) -> XrResult;
type PfnSuggestInteractionProfileBindings =
    unsafe extern "system" fn(XrInstance, *const XrInteractionProfileSuggestedBinding) -> XrResult;
type PfnAttachSessionActionSets = unsafe extern "system" fn(XrSession, *const XrSessionActionSetsAttachInfo) -> XrResult;
type PfnSyncActions = unsafe extern "system" fn(XrSession, *const XrActionsSyncInfo) -> XrResult;
type PfnGetActionStateBoolean =
    unsafe extern "system" fn(XrSession, *const XrActionStateGetInfo, *mut XrActionStateBoolean) -> XrResult;
type PfnGetActionStateFloat =
    unsafe extern "system" fn(XrSession, *const XrActionStateGetInfo, *mut XrActionStateFloat) -> XrResult;
type PfnGetActionStateVector2f =
    unsafe extern "system" fn(XrSession, *const XrActionStateGetInfo, *mut XrActionStateVector2f) -> XrResult;
type PfnCreateActionSpace = unsafe extern "system" fn(XrSession, *const XrActionSpaceCreateInfo, *mut XrSpace) -> XrResult;
type PfnLocateSpace = unsafe extern "system" fn(XrSpace, XrSpace, XrTime, *mut XrSpaceLocation) -> XrResult;

struct Functions {
    destroy_instance: PfnDestroyInstance,
    get_system: PfnGetSystem,
    get_d3d12_reqs: PfnGetD3D12GraphicsRequirementsKHR,
    create_session: PfnCreateSession,
    destroy_session: PfnDestroySession,
    create_reference_space: PfnCreateReferenceSpace,
    destroy_space: PfnDestroySpace,
    enum_view_configs: PfnEnumerateViewConfigurationViews,
    enum_swapchain_formats: PfnEnumerateSwapchainFormats,
    create_swapchain: PfnCreateSwapchain,
    destroy_swapchain: PfnDestroySwapchain,
    enum_swapchain_images: PfnEnumerateSwapchainImages,
    poll_event: PfnPollEvent,
    begin_session: PfnBeginSession,
    end_session: PfnEndSession,
    wait_frame: PfnWaitFrame,
    begin_frame: PfnBeginFrame,
    end_frame: PfnEndFrame,
    locate_views: PfnLocateViews,
    acquire_swapchain_image: PfnAcquireSwapchainImage,
    wait_swapchain_image: PfnWaitSwapchainImage,
    release_swapchain_image: PfnReleaseSwapchainImage,
    string_to_path: PfnStringToPath,
    create_action_set: PfnCreateActionSet,
    destroy_action_set: PfnDestroyActionSet,
    create_action: PfnCreateAction,
    suggest_bindings: PfnSuggestInteractionProfileBindings,
    attach_action_sets: PfnAttachSessionActionSets,
    sync_actions: PfnSyncActions,
    get_bool: PfnGetActionStateBoolean,
    get_float: PfnGetActionStateFloat,
    get_vec2: PfnGetActionStateVector2f,
    create_action_space: PfnCreateActionSpace,
    locate_space: PfnLocateSpace,
}

unsafe fn load_proc<T>(get_proc: PfnGetInstanceProcAddr, instance: XrInstance, name: &CStr) -> Result<T, String> {
    let mut pfn: Option<PfnVoid> = None;
    let r = unsafe { get_proc(instance, name.as_ptr(), &mut pfn) };
    if !xr_succeeded(r) {
        return Err(format!("xrGetInstanceProcAddr({}) failed: {r}", name.to_string_lossy()));
    }
    let Some(f) = pfn else {
        return Err(format!("xrGetInstanceProcAddr({}) returned null", name.to_string_lossy()));
    };
    Ok(unsafe { std::mem::transmute_copy(&f) })
}

fn wide_null(s: &OsStr) -> Vec<u16> {
    s.encode_wide().chain(std::iter::once(0)).collect()
}

fn exe_dir() -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let len = unsafe { GetModuleFileNameW(ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32) };
    if len == 0 || (len as usize) >= buf.len() {
        return None;
    }
    let path = PathBuf::from(String::from_utf16_lossy(&buf[..len as usize]));
    path.parent().map(PathBuf::from)
}

fn system_loader_directory() -> Option<PathBuf> {
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

    let mut buffer = [0u16; 32768];
    let len = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    (0 < len && len < buffer.len()).then(|| PathBuf::from(std::ffi::OsString::from_wide(&buffer[..len])))
}

fn openxr_loader_candidates(
    override_path: Option<&str>,
    directory: Option<PathBuf>,
    system: Option<PathBuf>,
) -> Vec<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Some(p) = override_path {
        let trimmed = p.trim();
        if !trimmed.is_empty() {
            candidates.push(PathBuf::from(trimmed));
        }
    }
    if let Some(dir) = directory {
        candidates.push(dir.join("openxr_loader.dll"));
    }
    // A bare filename may resolve to the rejected app-local DLL again.
    if let Some(dir) = system {
        candidates.push(dir.join("openxr_loader.dll"));
    }
    candidates.push(PathBuf::from("openxr_loader.dll"));
    candidates.push(PathBuf::from(
        r"C:\Program Files (x86)\Steam\steamapps\common\SteamVR\bin\win64\openxr_loader.dll",
    ));
    candidates.push(PathBuf::from(r"C:\Program Files\Steam\steamapps\common\SteamVR\bin\win64\openxr_loader.dll"));
    candidates
}

fn load_openxr_library() -> Result<(HMODULE, PathBuf, PfnGetInstanceProcAddr), String> {
    let override_path = std::env::var("VICKI_VR_OPENXR_LOADER").ok();
    let mut tried = Vec::new();
    for path in openxr_loader_candidates(override_path.as_deref(), exe_dir(), system_loader_directory()) {
        let w = wide_null(path.as_os_str());
        let h = unsafe { LoadLibraryW(w.as_ptr()) };
        if !h.is_null() {
            // Reject incomplete app-local loaders before trying the system runtime.
            unsafe {
                if let Some(sym) = GetProcAddress(h, b"xrGetInstanceProcAddr\0".as_ptr()) {
                    let get_proc: PfnGetInstanceProcAddr = std::mem::transmute(sym);
                    return Ok((h, path, get_proc));
                }
                FreeLibrary(h);
            }
            tried.push(format!("{} (missing xrGetInstanceProcAddr)", path.display()));
            continue;
        }
        tried.push(path.display().to_string());
    }
    Err(format!(
        "could not load openxr_loader.dll (tried: {}; set VICKI_VR_OPENXR_LOADER to its path)",
        tried.join(", ")
    ))
}

/// The OpenXR quad swapchain and its D3D12 images.
struct QuadSwapchain {
    handle: XrSwapchain,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    images: Vec<ID3D12Resource>,
}

/// One eye's OpenXR swapchain and its D3D12 images.
struct EyeSwapchain {
    handle: XrSwapchain,
    width: u32,
    height: u32,
    format: DXGI_FORMAT,
    images: Vec<ID3D12Resource>,
}

/// One OpenXR frame between `begin_frame` and `end_frame_empty` / `end_frame_quad` /
/// `end_frame_projection`.
pub struct AcquiredFrame {
    pub predicted_display_time: XrTime,
    pub predicted_display_period: XrDuration,
    pub views: [XrView; 2],
    pub orientation_valid: bool,
    pub position_valid: bool,
}

/// The CLI's eye swapchain size: the recommended size, scaled down under `cap` (largest side) and
/// within the runtime's limits, rounded down to a multiple of 8.
fn eye_size(rec_w: u32, max_w: u32, rec_h: u32, max_h: u32, cap: u32) -> (u32, u32) {
    let mut w = rec_w.max(1);
    let mut h = rec_h.max(1);
    let largest = w.max(h);
    if largest > cap {
        let s = cap as f32 / largest as f32;
        w = (w as f32 * s).round() as u32;
        h = (h as f32 * s).round() as u32;
    }
    w = w.clamp(256, max_w.max(256)) & !7;
    h = h.clamp(256, max_h.max(256)) & !7;
    (w.max(8), h.max(8))
}

/// Height in metres of the head-locked virtual screen for an aspect ratio.
pub fn quad_height_m(aspect: f32) -> f32 {
    (QUAD_WIDTH_M / aspect.max(0.5)).clamp(0.4, 1.45)
}

/// Destroys what `new` made so far after a failed start.
unsafe fn discard_session(fns: &Functions, session: XrSession, spaces: &[XrSpace], eyes: &[EyeSwapchain], instance: XrInstance, module: HMODULE) {
    unsafe {
        for e in eyes {
            if e.handle != XR_NULL_HANDLE {
                let _ = (fns.destroy_swapchain)(e.handle);
            }
        }
        for &s in spaces {
            if s != XR_NULL_HANDLE {
                let _ = (fns.destroy_space)(s);
            }
        }
        let _ = (fns.destroy_session)(session);
        let _ = (fns.destroy_instance)(instance);
        FreeLibrary(module);
    }
}

/// Polled VR controller sticks, triggers, grips, face/menu buttons and 6DoF hand poses.
#[derive(Clone, Copy, Debug, Default)]
pub struct VrControllerState {
    pub active: bool,
    pub left_x: f32,
    pub left_y: f32,
    pub right_x: f32,
    pub right_y: f32,
    pub left_trigger: f32,
    pub right_trigger: f32,
    pub left_grip: bool,
    pub right_grip: bool,
    pub a: bool,
    pub b: bool,
    pub a_touch: bool,
    pub b_touch: bool,
    pub x: bool,
    pub y: bool,
    pub left_stick_click: bool,
    pub right_stick_click: bool,
    pub right_thumbrest: bool,
    pub menu: bool,
    pub view: bool,
    pub left_bumper: bool,
    pub right_bumper: bool,
    pub dpad_up: bool,
    pub dpad_down: bool,
    pub dpad_left: bool,
    pub dpad_right: bool,
    /// Validated left and right grip poses, independent of the right aim ray.
    pub grips: [Option<XrPosef>; 2],
    pub left_pos: XrVector3f,
    pub left_pos_valid: bool,
    pub right_pos: XrVector3f,
    pub right_pos_valid: bool,
    pub right_aim_quat: XrQuaternionf,
    pub right_aim_valid: bool,
    /// Head-local eye gaze tangent `(tx, ty)` (`+X` right, `+Y` up); not driven here.
    pub eye_gaze_tan: [f32; 2],
    pub eye_gaze_valid: bool,
}

/// Grip and aim poses of both controllers: (pose, position valid, orientation valid).
#[derive(Clone, Copy, Debug)]
pub struct HandPoses {
    pub left_grip: (XrPosef, bool, bool),
    pub left_aim: (XrPosef, bool, bool),
    pub right_grip: (XrPosef, bool, bool),
    pub right_aim: (XrPosef, bool, bool),
}

struct ControllerActions {
    set: XrActionSet,
    left_stick: XrAction,
    right_stick: XrAction,
    left_stick_click: XrAction,
    right_stick_click: XrAction,
    right_thumbrest: XrAction,
    left_trigger: XrAction,
    right_trigger: XrAction,
    left_grip: XrAction,
    right_grip: XrAction,
    btn_a: XrAction,
    btn_b: XrAction,
    btn_a_touch: XrAction,
    btn_b_touch: XrAction,
    btn_x: XrAction,
    btn_y: XrAction,
    btn_menu: XrAction,
    left_pose: XrAction,
    right_pose: XrAction,
    left_space: XrSpace,
    right_space: XrSpace,
    left_pointer: XrAction,
    left_pointer_space: XrSpace,
    glove_pose: XrAction,
    glove_space: XrSpace,
}

/// Live OpenXR D3D12 session: stereo eye swapchains (Classic) and the virtual-screen quad (Native).
pub struct OpenXrSession {
    module: HMODULE,
    instance: XrInstance,
    system_id: XrSystemId,
    session: XrSession,
    space: XrSpace,
    view_space: XrSpace,
    fns: Functions,
    actions: Option<ControllerActions>,
    eyes: [EyeSwapchain; 2],
    eye_acquired: [bool; 2],
    eye_indices: [u32; 2],
    quad: Option<QuadSwapchain>,
    quad_acquired: bool,
    quad_visible: bool,
    quad_aspect: f32,
    pub session_state: i32,
    pub session_running: bool,
    pub exit_requested: bool,
}

// SAFETY: OpenXR handles are thread-safe when used by the single display worker that owns this session.
unsafe impl Send for OpenXrSession {}

impl OpenXrSession {
    fn connect() -> Result<(HMODULE, XrInstance, XrSystemId, Functions), String> {
        let (module, loaded_path, get_proc) = load_openxr_library()?;
        tracing::info!(path = %loaded_path.display(), "vr: loaded OpenXR loader");

        let create_instance: PfnCreateInstance = unsafe { load_proc(get_proc, XR_NULL_HANDLE, c"xrCreateInstance") }
            .inspect_err(|_| unsafe {
                FreeLibrary(module);
            })?;

        let mut app_info = XrApplicationInfo {
            applicationName: [0; 128],
            applicationVersion: 1,
            engineName: [0; 128],
            engineVersion: 1,
            apiVersion: XR_CURRENT_API_VERSION,
        };
        copy_cstr(&mut app_info.applicationName, b"Victoria VR");
        copy_cstr(&mut app_info.engineName, b"victoria");

        let ext_d3d12 = CString::new("XR_KHR_D3D12_enable").unwrap();
        let exts = [ext_d3d12.as_ptr()];
        let ici = XrInstanceCreateInfo {
            ty: XR_TYPE_INSTANCE_CREATE_INFO,
            next: ptr::null(),
            createFlags: 0,
            applicationInfo: app_info,
            enabledApiLayerCount: 0,
            enabledApiLayerNames: ptr::null(),
            enabledExtensionCount: exts.len() as u32,
            enabledExtensionNames: exts.as_ptr(),
        };
        let mut instance: XrInstance = XR_NULL_HANDLE;
        let r = unsafe { create_instance(&ici, &mut instance) };
        if !xr_succeeded(r) || instance == XR_NULL_HANDLE {
            unsafe { FreeLibrary(module) };
            return Err(format!(
                "xrCreateInstance failed (XrResult={r}); is an OpenXR runtime (SteamVR / WMR / Oculus) running?"
            ));
        }

        let load_all = || -> Result<Functions, String> {
            unsafe {
                Ok(Functions {
                    destroy_instance: load_proc(get_proc, instance, c"xrDestroyInstance")?,
                    get_system: load_proc(get_proc, instance, c"xrGetSystem")?,
                    get_d3d12_reqs: load_proc(get_proc, instance, c"xrGetD3D12GraphicsRequirementsKHR")?,
                    create_session: load_proc(get_proc, instance, c"xrCreateSession")?,
                    destroy_session: load_proc(get_proc, instance, c"xrDestroySession")?,
                    create_reference_space: load_proc(get_proc, instance, c"xrCreateReferenceSpace")?,
                    destroy_space: load_proc(get_proc, instance, c"xrDestroySpace")?,
                    enum_view_configs: load_proc(get_proc, instance, c"xrEnumerateViewConfigurationViews")?,
                    enum_swapchain_formats: load_proc(get_proc, instance, c"xrEnumerateSwapchainFormats")?,
                    create_swapchain: load_proc(get_proc, instance, c"xrCreateSwapchain")?,
                    destroy_swapchain: load_proc(get_proc, instance, c"xrDestroySwapchain")?,
                    enum_swapchain_images: load_proc(get_proc, instance, c"xrEnumerateSwapchainImages")?,
                    poll_event: load_proc(get_proc, instance, c"xrPollEvent")?,
                    begin_session: load_proc(get_proc, instance, c"xrBeginSession")?,
                    end_session: load_proc(get_proc, instance, c"xrEndSession")?,
                    wait_frame: load_proc(get_proc, instance, c"xrWaitFrame")?,
                    begin_frame: load_proc(get_proc, instance, c"xrBeginFrame")?,
                    end_frame: load_proc(get_proc, instance, c"xrEndFrame")?,
                    locate_views: load_proc(get_proc, instance, c"xrLocateViews")?,
                    acquire_swapchain_image: load_proc(get_proc, instance, c"xrAcquireSwapchainImage")?,
                    wait_swapchain_image: load_proc(get_proc, instance, c"xrWaitSwapchainImage")?,
                    release_swapchain_image: load_proc(get_proc, instance, c"xrReleaseSwapchainImage")?,
                    string_to_path: load_proc(get_proc, instance, c"xrStringToPath")?,
                    create_action_set: load_proc(get_proc, instance, c"xrCreateActionSet")?,
                    destroy_action_set: load_proc(get_proc, instance, c"xrDestroyActionSet")?,
                    create_action: load_proc(get_proc, instance, c"xrCreateAction")?,
                    suggest_bindings: load_proc(get_proc, instance, c"xrSuggestInteractionProfileBindings")?,
                    attach_action_sets: load_proc(get_proc, instance, c"xrAttachSessionActionSets")?,
                    sync_actions: load_proc(get_proc, instance, c"xrSyncActions")?,
                    get_bool: load_proc(get_proc, instance, c"xrGetActionStateBoolean")?,
                    get_float: load_proc(get_proc, instance, c"xrGetActionStateFloat")?,
                    get_vec2: load_proc(get_proc, instance, c"xrGetActionStateVector2f")?,
                    create_action_space: load_proc(get_proc, instance, c"xrCreateActionSpace")?,
                    locate_space: load_proc(get_proc, instance, c"xrLocateSpace")?,
                })
            }
        };

        let fns = match load_all() {
            Ok(f) => f,
            Err(e) => {
                unsafe {
                    if let Ok(destroy) = load_proc::<PfnDestroyInstance>(get_proc, instance, c"xrDestroyInstance") {
                        destroy(instance);
                    }
                    FreeLibrary(module);
                }
                return Err(e);
            }
        };

        let sgi = XrSystemGetInfo {
            ty: XR_TYPE_SYSTEM_GET_INFO,
            next: ptr::null(),
            formFactor: XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY,
        };
        let mut system_id: XrSystemId = XR_NULL_SYSTEM_ID;
        let r = unsafe { (fns.get_system)(instance, &sgi, &mut system_id) };
        if !xr_succeeded(r) || system_id == XR_NULL_SYSTEM_ID {
            unsafe {
                (fns.destroy_instance)(instance);
                FreeLibrary(module);
            }
            return Err(format!("xrGetSystem(HMD) failed (XrResult={r}); no VR headset detected"));
        }

        Ok((module, instance, system_id, fns))
    }

    /// Creates a D3D12-backed OpenXR session. Stage 1 uses one head-locked quad layer; no eye swapchains exist.
    pub fn new(device: &ID3D12Device, queue: &ID3D12CommandQueue) -> Result<Self, String> {
        let (module, instance, system_id, fns) = Self::connect()?;
        // OpenXR spec mandates calling xrGetD3D12GraphicsRequirementsKHR before xrCreateSession.
        let mut reqs = XrGraphicsRequirementsD3D12KHR {
            ty: XR_TYPE_GRAPHICS_REQUIREMENTS_D3D12_KHR,
            next: ptr::null_mut(),
            adapterLuid: LUID { LowPart: 0, HighPart: 0 },
            minFeatureLevel: D3D_FEATURE_LEVEL(0),
        };
        let r = unsafe { (fns.get_d3d12_reqs)(instance, system_id, &mut reqs) };
        if !xr_succeeded(r) {
            unsafe {
                (fns.destroy_instance)(instance);
                FreeLibrary(module);
            }
            return Err(format!("xrGetD3D12GraphicsRequirementsKHR failed (XrResult={r})"));
        }

        let binding = XrGraphicsBindingD3D12KHR {
            ty: XR_TYPE_GRAPHICS_BINDING_D3D12_KHR,
            next: ptr::null(),
            device: device.as_raw(),
            queue: queue.as_raw(),
        };
        let sci = XrSessionCreateInfo {
            ty: XR_TYPE_SESSION_CREATE_INFO,
            next: ptr::from_ref(&binding).cast(),
            createFlags: 0,
            systemId: system_id,
        };
        let mut session: XrSession = XR_NULL_HANDLE;
        let r = unsafe { (fns.create_session)(instance, &sci, &mut session) };
        if !xr_succeeded(r) || session == XR_NULL_HANDLE {
            unsafe {
                (fns.destroy_instance)(instance);
                FreeLibrary(module);
            }
            return Err(format!("xrCreateSession(D3D12) failed (XrResult={r})"));
        }

        // LOCAL space for stereo projection, VIEW space for the head-locked quad.
        let make_space = |kind: i32, label: &str| -> Result<XrSpace, String> {
            let rsci = XrReferenceSpaceCreateInfo {
                ty: XR_TYPE_REFERENCE_SPACE_CREATE_INFO,
                next: ptr::null(),
                referenceSpaceType: kind,
                poseInReferenceSpace: XrPosef::IDENTITY,
            };
            let mut space: XrSpace = XR_NULL_HANDLE;
            let r = unsafe { (fns.create_reference_space)(session, &rsci, &mut space) };
            if xr_succeeded(r) && space != XR_NULL_HANDLE {
                Ok(space)
            } else {
                Err(format!("xrCreateReferenceSpace({label}) failed (XrResult={r})"))
            }
        };
        let (space, view_space) = match (make_space(XR_REFERENCE_SPACE_TYPE_LOCAL, "LOCAL"), make_space(XR_REFERENCE_SPACE_TYPE_VIEW, "VIEW")) {
            (Ok(a), Ok(b)) => (a, b),
            (a, b) => {
                let err = a.as_ref().err().or(b.as_ref().err()).cloned().unwrap_or_else(|| "xrCreateReferenceSpace failed".into());
                unsafe { discard_session(&fns, session, &[a.as_ref().copied().unwrap_or(XR_NULL_HANDLE), b.as_ref().copied().unwrap_or(XR_NULL_HANDLE)], &[], instance, module) };
                return Err(err);
            }
        };

        // The runtime's recommended stereo eye sizes.
        let mut view_count = 0u32;
        let r = unsafe { (fns.enum_view_configs)(instance, system_id, XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO, 0, &mut view_count, ptr::null_mut()) };
        if !xr_succeeded(r) || view_count < 2 {
            unsafe { discard_session(&fns, session, &[space, view_space], &[], instance, module) };
            return Err(format!("xrEnumerateViewConfigurationViews failed (XrResult={r}, count={view_count})"));
        }
        let mut configs = vec![
            XrViewConfigurationView {
                ty: XR_TYPE_VIEW_CONFIGURATION_VIEW,
                next: ptr::null_mut(),
                recommendedImageRectWidth: 0,
                maxImageRectWidth: 0,
                recommendedImageRectHeight: 0,
                maxImageRectHeight: 0,
                recommendedSwapchainSampleCount: 1,
                maxSwapchainSampleCount: 1,
            };
            view_count as usize
        ];
        let r = unsafe { (fns.enum_view_configs)(instance, system_id, XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO, view_count, &mut view_count, configs.as_mut_ptr()) };
        if !xr_succeeded(r) || view_count < 2 {
            unsafe { discard_session(&fns, session, &[space, view_space], &[], instance, module) };
            return Err(format!("xrEnumerateViewConfigurationViews fill failed (XrResult={r})"));
        }

        let mut fmt_count = 0u32;
        let _ = unsafe { (fns.enum_swapchain_formats)(session, 0, &mut fmt_count, ptr::null_mut()) };
        let mut fmts = vec![0i64; fmt_count as usize];
        if fmt_count > 0 {
            let _ = unsafe { (fns.enum_swapchain_formats)(session, fmt_count, &mut fmt_count, fmts.as_mut_ptr()) };
        }
        let preferred = [DXGI_FORMAT_R8G8B8A8_UNORM_SRGB, DXGI_FORMAT_R8G8B8A8_UNORM, DXGI_FORMAT_R10G10B10A2_UNORM];
        let chosen_format = preferred
            .into_iter()
            .find(|f| fmts.contains(&(f.0 as i64)))
            .unwrap_or_else(|| fmts.first().map(|&f| DXGI_FORMAT(f as i32)).unwrap_or(DXGI_FORMAT_R8G8B8A8_UNORM));

        // Eye swapchains at the recommended size, largest side capped at 2048 for performance.
        let make_eye = |v: &XrViewConfigurationView| -> Result<EyeSwapchain, String> {
            let (w, h) = eye_size(v.recommendedImageRectWidth, v.maxImageRectWidth, v.recommendedImageRectHeight, v.maxImageRectHeight, 2048);
            let info = XrSwapchainCreateInfo {
                ty: XR_TYPE_SWAPCHAIN_CREATE_INFO,
                next: ptr::null(),
                createFlags: 0,
                usageFlags: XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT | XR_SWAPCHAIN_USAGE_SAMPLED_BIT | XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT,
                format: chosen_format.0 as i64,
                sampleCount: 1,
                width: w,
                height: h,
                faceCount: 1,
                arraySize: 1,
                mipCount: 1,
            };
            let mut handle: XrSwapchain = XR_NULL_HANDLE;
            let r = unsafe { (fns.create_swapchain)(session, &info, &mut handle) };
            if !xr_succeeded(r) || handle == XR_NULL_HANDLE {
                return Err(format!("xrCreateSwapchain(eye {w}x{h} fmt {}) failed: {r}", chosen_format.0));
            }
            let mut img_count = 0u32;
            let r = unsafe { (fns.enum_swapchain_images)(handle, 0, &mut img_count, ptr::null_mut()) };
            if !xr_succeeded(r) || img_count == 0 {
                unsafe { (fns.destroy_swapchain)(handle) };
                return Err(format!("xrEnumerateSwapchainImages(eye count) failed: {r}"));
            }
            let mut raw_imgs = vec![
                XrSwapchainImageD3D12KHR { ty: XR_TYPE_SWAPCHAIN_IMAGE_D3D12_KHR, next: ptr::null_mut(), texture: ptr::null_mut() };
                img_count as usize
            ];
            let r = unsafe { (fns.enum_swapchain_images)(handle, img_count, &mut img_count, raw_imgs.as_mut_ptr()) };
            if !xr_succeeded(r) {
                unsafe { (fns.destroy_swapchain)(handle) };
                return Err(format!("xrEnumerateSwapchainImages(eye fill) failed: {r}"));
            }
            let mut images = Vec::with_capacity(img_count as usize);
            for img in &raw_imgs {
                let Some(res) = (unsafe { ID3D12Resource::from_raw_borrowed(&img.texture) }) else {
                    unsafe { (fns.destroy_swapchain)(handle) };
                    return Err("OpenXR returned a null eye swapchain image".into());
                };
                images.push(res.clone());
            }
            Ok(EyeSwapchain { handle, width: w, height: h, format: chosen_format, images })
        };
        let left = match make_eye(&configs[0]) {
            Ok(e) => e,
            Err(e) => {
                unsafe { discard_session(&fns, session, &[space, view_space], &[], instance, module) };
                return Err(e);
            }
        };
        let right = match make_eye(&configs[1]) {
            Ok(e) => e,
            Err(e) => {
                unsafe { discard_session(&fns, session, &[space, view_space], std::slice::from_ref(&left), instance, module) };
                return Err(e);
            }
        };
        let actions = match init_controller_actions(&fns, instance, session) {
            Ok(a) => {
                tracing::info!("vr: OpenXR controller action set ready");
                Some(a)
            }
            Err(e) => {
                tracing::warn!(error = %e, "vr: OpenXR controller actions unavailable; controllers are off");
                None
            }
        };
        tracing::info!(eye_w = left.width, eye_h = left.height, format = chosen_format.0, "vr: OpenXR D3D12 session initialized (stereo eyes)");
        Ok(Self {
            module,
            instance,
            system_id,
            session,
            space,
            view_space,
            fns,
            actions,
            eyes: [left, right],
            eye_acquired: [false; 2],
            eye_indices: [0; 2],
            quad: None,
            quad_acquired: false,
            quad_visible: false,
            quad_aspect: 16.0 / 9.0,
            session_state: XR_SESSION_STATE_UNKNOWN,
            session_running: false,
            exit_requested: false,
        })
    }

    /// Polls OpenXR events and drives the session state machine (`READY` -> `xrBeginSession`, etc.).
    pub fn poll_events(&mut self) {
        loop {
            let mut ev = XrEventDataBuffer {
                ty: XR_TYPE_EVENT_DATA_BUFFER,
                next: ptr::null(),
                varying: [0; 4000],
            };
            let r = unsafe { (self.fns.poll_event)(self.instance, &mut ev) };
            if r != XR_SUCCESS {
                break;
            }
            match ev.ty {
                XR_TYPE_EVENT_DATA_SESSION_STATE_CHANGED => {
                    let changed = unsafe { &*ptr::from_ref(&ev).cast::<XrEventDataSessionStateChanged>() };
                    self.session_state = changed.state;
                    tracing::info!(state = changed.state, "vr: OpenXR session state changed");
                    match changed.state {
                        XR_SESSION_STATE_READY if !self.session_running => {
                            let bi = XrSessionBeginInfo {
                                ty: XR_TYPE_SESSION_BEGIN_INFO,
                                next: ptr::null(),
                                primaryViewConfigurationType: XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO,
                            };
                            let br = unsafe { (self.fns.begin_session)(self.session, &bi) };
                            if xr_succeeded(br) {
                                self.session_running = true;
                                tracing::info!("vr: OpenXR session running");
                            } else {
                                tracing::warn!(result = br, "vr: xrBeginSession failed");
                            }
                        }
                        XR_SESSION_STATE_STOPPING => {
                            if self.session_running {
                                let _ = unsafe { (self.fns.end_session)(self.session) };
                                self.session_running = false;
                            }
                        }
                        XR_SESSION_STATE_EXITING | XR_SESSION_STATE_LOSS_PENDING => {
                            self.exit_requested = true;
                        }
                        _ => {}
                    }
                }
                XR_TYPE_EVENT_DATA_INSTANCE_LOSS_PENDING => {
                    self.exit_requested = true;
                }
                _ => {}
            }
        }
    }

    /// Waits for the next OpenXR frame and begins it. `Ok(None)` means no frame must be rendered.
    pub fn begin_frame(&mut self) -> Result<Option<AcquiredFrame>, String> {
        self.poll_events();
        if self.exit_requested || !self.session_running {
            return Ok(None);
        }
        let info = XrFrameWaitInfo { ty: XR_TYPE_FRAME_WAIT_INFO, next: ptr::null() };
        let mut state = XrFrameState {
            ty: XR_TYPE_FRAME_STATE,
            next: ptr::null_mut(),
            predictedDisplayTime: 0,
            predictedDisplayPeriod: 0,
            shouldRender: XR_FALSE,
        };
        let r = unsafe { (self.fns.wait_frame)(self.session, &info, &mut state) };
        if !xr_succeeded(r) {
            return Err(format!("xrWaitFrame failed: {r}"));
        }
        let begin_info = XrFrameBeginInfo { ty: XR_TYPE_FRAME_BEGIN_INFO, next: ptr::null() };
        let r = unsafe { (self.fns.begin_frame)(self.session, &begin_info) };
        if !xr_succeeded(r) {
            return Err(format!("xrBeginFrame failed: {r}"));
        }
        if state.shouldRender == XR_FALSE {
            self.submit_layers(state.predictedDisplayTime, &[]);
            return Ok(None);
        }
        let locate = XrViewLocateInfo {
            ty: XR_TYPE_VIEW_LOCATE_INFO,
            next: ptr::null(),
            viewConfigurationType: XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO,
            displayTime: state.predictedDisplayTime,
            space: self.space,
        };
        let mut view_state = XrViewState { ty: XR_TYPE_VIEW_STATE, next: ptr::null_mut(), viewStateFlags: 0 };
        let mut views = [XrView::default(); 2];
        let mut view_count = 0u32;
        let r = unsafe { (self.fns.locate_views)(self.session, &locate, &mut view_state, 2, &mut view_count, views.as_mut_ptr()) };
        if !xr_succeeded(r) || view_count < 2 {
            tracing::warn!(result = r, view_count, "vr: xrLocateViews failed");
            self.submit_layers(state.predictedDisplayTime, &[]);
            return Err(format!("xrLocateViews failed (XrResult={r}, count={view_count})"));
        }
        Ok(Some(AcquiredFrame {
            predicted_display_time: state.predictedDisplayTime,
            predicted_display_period: state.predictedDisplayPeriod,
            views,
            orientation_valid: view_state.viewStateFlags & XR_VIEW_STATE_ORIENTATION_VALID_BIT != 0,
            position_valid: view_state.viewStateFlags & XR_VIEW_STATE_POSITION_VALID_BIT != 0,
        }))
    }

    pub fn eye_width(&self) -> u32 {
        self.eyes[0].width
    }

    pub fn eye_height(&self) -> u32 {
        self.eyes[0].height
    }

    pub fn eye_format(&self) -> DXGI_FORMAT {
        self.eyes[0].format
    }

    /// Acquires and waits for one image of each eye swapchain.
    pub fn acquire_eye_images(&mut self) -> Result<[ID3D12Resource; 2], String> {
        self.release_eye_images();
        for e in 0..2 {
            let acq = XrSwapchainImageAcquireInfo { ty: XR_TYPE_SWAPCHAIN_IMAGE_ACQUIRE_INFO, next: ptr::null() };
            let mut idx = 0u32;
            let r = unsafe { (self.fns.acquire_swapchain_image)(self.eyes[e].handle, &acq, &mut idx) };
            if !xr_succeeded(r) {
                self.release_eye_images();
                return Err(format!("xrAcquireSwapchainImage(eye={e}) failed: {r}"));
            }
            self.eye_indices[e] = idx;
            self.eye_acquired[e] = true;
            let wait = XrSwapchainImageWaitInfo { ty: XR_TYPE_SWAPCHAIN_IMAGE_WAIT_INFO, next: ptr::null(), timeout: 100_000_000 };
            let r = unsafe { (self.fns.wait_swapchain_image)(self.eyes[e].handle, &wait) };
            if !xr_succeeded(r) {
                self.release_eye_images();
                return Err(format!("xrWaitSwapchainImage(eye={e}) failed: {r}"));
            }
        }
        let left = self.eyes[0].images.get(self.eye_indices[0] as usize).cloned();
        let right = self.eyes[1].images.get(self.eye_indices[1] as usize).cloned();
        match (left, right) {
            (Some(l), Some(r)) => Ok([l, r]),
            _ => {
                self.release_eye_images();
                Err("eye image index out of range".into())
            }
        }
    }

    pub fn release_eye_images(&mut self) {
        for e in 0..2 {
            if self.eye_acquired[e] {
                let rel = XrSwapchainImageReleaseInfo { ty: XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO, next: ptr::null() };
                let _ = unsafe { (self.fns.release_swapchain_image)(self.eyes[e].handle, &rel) };
                self.eye_acquired[e] = false;
            }
        }
    }

    /// Ensures the quad swapchain matches `w x h` and `format`, then acquires and waits for one writable image.
    pub fn acquire_quad_image(&mut self, w: u32, h: u32, format: DXGI_FORMAT) -> Result<ID3D12Resource, String> {
        let needs_create = match self.quad.as_ref() {
            Some(q) => q.width != w || q.height != h || q.format != format,
            None => true,
        };
        if needs_create {
            if let Some(mut old) = self.quad.take() {
                old.images.clear();
                if old.handle != XR_NULL_HANDLE {
                    unsafe {
                        let _ = (self.fns.destroy_swapchain)(old.handle);
                    }
                }
            }
            let mut fmt_count = 0u32;
            let _ = unsafe { (self.fns.enum_swapchain_formats)(self.session, 0, &mut fmt_count, ptr::null_mut()) };
            let mut fmts = vec![0i64; fmt_count as usize];
            if fmt_count > 0 {
                let _ = unsafe {
                    (self.fns.enum_swapchain_formats)(self.session, fmt_count, &mut fmt_count, fmts.as_mut_ptr())
                };
            }
            if !fmts.is_empty() && !fmts.contains(&(format.0 as i64)) {
                return Err(format!(
                    "OpenXR runtime does not accept DXGI format {} for the virtual screen quad (accepted: {fmts:?})",
                    format.0
                ));
            }
            let usage_candidates = [
                XR_SWAPCHAIN_USAGE_SAMPLED_BIT | XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT,
                XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT
                    | XR_SWAPCHAIN_USAGE_SAMPLED_BIT
                    | XR_SWAPCHAIN_USAGE_TRANSFER_DST_BIT,
            ];
            let mut handle: XrSwapchain = XR_NULL_HANDLE;
            let mut last_err = 0i32;
            for &usage in &usage_candidates {
                let info = XrSwapchainCreateInfo {
                    ty: XR_TYPE_SWAPCHAIN_CREATE_INFO,
                    next: ptr::null(),
                    createFlags: 0,
                    usageFlags: usage,
                    format: format.0 as i64,
                    sampleCount: 1,
                    width: w,
                    height: h,
                    faceCount: 1,
                    arraySize: 1,
                    mipCount: 1,
                };
                let mut sc: XrSwapchain = XR_NULL_HANDLE;
                let r = unsafe { (self.fns.create_swapchain)(self.session, &info, &mut sc) };
                if xr_succeeded(r) && sc != XR_NULL_HANDLE {
                    handle = sc;
                    break;
                }
                last_err = r;
            }
            if handle == XR_NULL_HANDLE {
                return Err(format!("xrCreateSwapchain(quad {w}x{h} fmt {}) failed: {last_err}", format.0));
            }
            let mut img_count = 0u32;
            let r = unsafe { (self.fns.enum_swapchain_images)(handle, 0, &mut img_count, ptr::null_mut()) };
            if !xr_succeeded(r) || img_count == 0 {
                unsafe { (self.fns.destroy_swapchain)(handle) };
                return Err(format!("xrEnumerateSwapchainImages(count) failed: {r}"));
            }
            let mut raw_imgs = vec![
                XrSwapchainImageD3D12KHR {
                    ty: XR_TYPE_SWAPCHAIN_IMAGE_D3D12_KHR,
                    next: ptr::null_mut(),
                    texture: ptr::null_mut(),
                };
                img_count as usize
            ];
            let r = unsafe {
                (self.fns.enum_swapchain_images)(handle, img_count, &mut img_count, raw_imgs.as_mut_ptr())
            };
            if !xr_succeeded(r) {
                unsafe { (self.fns.destroy_swapchain)(handle) };
                return Err(format!("xrEnumerateSwapchainImages(fill) failed: {r}"));
            }
            let mut images = Vec::with_capacity(img_count as usize);
            for img in &raw_imgs {
                if img.texture.is_null() {
                    unsafe { (self.fns.destroy_swapchain)(handle) };
                    return Err("OpenXR returned null quad swapchain image".into());
                }
                let res: ID3D12Resource = unsafe {
                    ID3D12Resource::from_raw_borrowed(&img.texture)
                        .ok_or_else(|| "invalid quad ID3D12Resource pointer".to_string())?
                        .clone()
                };
                images.push(res);
            }
            tracing::info!(width = w, height = h, format = format.0, images = images.len(), "vr: OpenXR quad swapchain created");
            self.quad = Some(QuadSwapchain { handle, width: w, height: h, format, images });
        }
        let q = self.quad.as_ref().ok_or("quad swapchain missing")?;
        let mut idx = 0u32;
        let acq = XrSwapchainImageAcquireInfo { ty: XR_TYPE_SWAPCHAIN_IMAGE_ACQUIRE_INFO, next: ptr::null() };
        let r = unsafe { (self.fns.acquire_swapchain_image)(q.handle, &acq, &mut idx) };
        if !xr_succeeded(r) {
            return Err(format!("xrAcquireSwapchainImage(quad) failed: {r}"));
        }
        let wait = XrSwapchainImageWaitInfo {
            ty: XR_TYPE_SWAPCHAIN_IMAGE_WAIT_INFO,
            next: ptr::null(),
            timeout: 100_000_000,
        };
        let r = unsafe { (self.fns.wait_swapchain_image)(q.handle, &wait) };
        if !xr_succeeded(r) {
            let rel = XrSwapchainImageReleaseInfo { ty: XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO, next: ptr::null() };
            let _ = unsafe { (self.fns.release_swapchain_image)(q.handle, &rel) };
            return Err(format!("xrWaitSwapchainImage(quad) failed: {r}"));
        }
        self.quad_acquired = true;
        let Some(res) = q.images.get(idx as usize).cloned() else {
            let rel = XrSwapchainImageReleaseInfo { ty: XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO, next: ptr::null() };
            let _ = unsafe { (self.fns.release_swapchain_image)(q.handle, &rel) };
            self.quad_acquired = false;
            return Err(format!("quad image index {idx} out of range"));
        };
        Ok(res)
    }

    pub fn release_quad_image(&mut self) {
        if self.quad_acquired
            && let Some(ref q) = self.quad
        {
            let rel = XrSwapchainImageReleaseInfo { ty: XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO, next: ptr::null() };
            let _ = unsafe { (self.fns.release_swapchain_image)(q.handle, &rel) };
        }
        self.quad_acquired = false;
    }

    pub fn set_quad_visible(&mut self, visible: bool, aspect: f32) {
        self.quad_visible = visible;
        if aspect.is_finite() && aspect > 0.2 && aspect < 5.0 {
            self.quad_aspect = aspect;
        }
    }

    fn submit_layers(&mut self, display_time: XrTime, layers: &[*const XrCompositionLayerBaseHeader]) {
        let end_info = XrFrameEndInfo {
            ty: XR_TYPE_FRAME_END_INFO,
            next: ptr::null(),
            displayTime: display_time,
            environmentBlendMode: XR_ENVIRONMENT_BLEND_MODE_OPAQUE,
            layerCount: layers.len() as u32,
            layers: if layers.is_empty() { ptr::null() } else { layers.as_ptr() },
        };
        let r = unsafe { (self.fns.end_frame)(self.session, &end_info) };
        if !xr_succeeded(r) {
            tracing::warn!(result = r, layers = layers.len(), "vr: xrEndFrame failed");
        }
    }

    /// Ends the frame with no layers (used when no game picture is ready yet).
    pub fn end_frame_empty(&mut self, frame: &AcquiredFrame) {
        self.release_eye_images();
        self.submit_layers(frame.predicted_display_time, &[]);
    }

    /// Releases both eye images and ends the frame with the stereo projection layer. `render_poses`
    /// and `submit_fovs` are the view poses/FOVs the pair was warped for.
    pub fn end_frame_projection(&mut self, frame: &AcquiredFrame, render_poses: [XrPosef; 2], submit_fovs: [XrFovf; 2]) -> Result<(), String> {
        self.release_eye_images();
        let proj_views = [0usize, 1].map(|e| XrCompositionLayerProjectionView {
            ty: XR_TYPE_COMPOSITION_LAYER_PROJECTION_VIEW,
            next: ptr::null(),
            pose: render_poses[e],
            fov: submit_fovs[e],
            subImage: XrSwapchainSubImage {
                swapchain: self.eyes[e].handle,
                imageRect: XrRect2Di {
                    offset: XrOffset2Di { x: 0, y: 0 },
                    extent: XrExtent2Di { width: self.eyes[e].width as i32, height: self.eyes[e].height as i32 },
                },
                imageArrayIndex: 0,
            },
        });
        let proj_layer = XrCompositionLayerProjection {
            ty: XR_TYPE_COMPOSITION_LAYER_PROJECTION,
            next: ptr::null(),
            layerFlags: 0,
            space: self.space,
            viewCount: 2,
            views: proj_views.as_ptr(),
        };
        let ptrs = [ptr::from_ref(&proj_layer).cast::<XrCompositionLayerBaseHeader>()];
        self.submit_layers(frame.predicted_display_time, &ptrs);
        Ok(())
    }

    /// Ends the frame with the virtual-screen quad layer (or no layers when it is hidden).
    /// Reads the controllers at `display_time`: sticks, triggers, grips, buttons and the two hand
    /// poses (grip origin with the pointing orientation where the runtime has one). Call after
    /// `begin_frame`, which polls events and keeps `session_state` current. Returns the default
    /// (inactive) state when the session is not running, not focused, or has no action set.
    pub fn poll_controllers(&self, display_time: XrTime) -> VrControllerState {
        let Some(ref a) = self.actions else {
            return VrControllerState::default();
        };
        if !self.session_running || self.session_state != XR_SESSION_STATE_FOCUSED {
            return VrControllerState::default();
        }
        let active_set = XrActiveActionSet { actionSet: a.set, subactionPath: XR_NULL_PATH };
        let sync = XrActionsSyncInfo {
            ty: XR_TYPE_ACTIONS_SYNC_INFO,
            next: ptr::null(),
            countActiveActionSets: 1,
            activeActionSets: &active_set,
        };
        let r = unsafe { (self.fns.sync_actions)(self.session, &sync) };
        if !xr_succeeded(r) {
            return VrControllerState::default();
        }
        let any_active = std::cell::Cell::new(false);
        let get_v2 = |action: XrAction| -> (f32, f32) {
            if action == XR_NULL_HANDLE {
                return (0.0, 0.0);
            }
            let gi = XrActionStateGetInfo { ty: XR_TYPE_ACTION_STATE_GET_INFO, next: ptr::null(), action, subactionPath: XR_NULL_PATH };
            let mut st = XrActionStateVector2f {
                ty: XR_TYPE_ACTION_STATE_VECTOR2F,
                next: ptr::null_mut(),
                currentState: XrVector2f::default(),
                changedSinceLastSync: XR_FALSE,
                lastChangeTime: 0,
                isActive: XR_FALSE,
            };
            if xr_succeeded(unsafe { (self.fns.get_vec2)(self.session, &gi, &mut st) }) && st.isActive != XR_FALSE {
                any_active.set(true);
                (st.currentState.x.clamp(-1.0, 1.0), st.currentState.y.clamp(-1.0, 1.0))
            } else {
                (0.0, 0.0)
            }
        };
        let get_f = |action: XrAction| -> f32 {
            if action == XR_NULL_HANDLE {
                return 0.0;
            }
            let gi = XrActionStateGetInfo { ty: XR_TYPE_ACTION_STATE_GET_INFO, next: ptr::null(), action, subactionPath: XR_NULL_PATH };
            let mut st = XrActionStateFloat {
                ty: XR_TYPE_ACTION_STATE_FLOAT,
                next: ptr::null_mut(),
                currentState: 0.0,
                changedSinceLastSync: XR_FALSE,
                lastChangeTime: 0,
                isActive: XR_FALSE,
            };
            if xr_succeeded(unsafe { (self.fns.get_float)(self.session, &gi, &mut st) }) && st.isActive != XR_FALSE {
                any_active.set(true);
                st.currentState.clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        let get_b = |action: XrAction| -> bool {
            if action == XR_NULL_HANDLE {
                return false;
            }
            let gi = XrActionStateGetInfo { ty: XR_TYPE_ACTION_STATE_GET_INFO, next: ptr::null(), action, subactionPath: XR_NULL_PATH };
            let mut st = XrActionStateBoolean {
                ty: XR_TYPE_ACTION_STATE_BOOLEAN,
                next: ptr::null_mut(),
                currentState: XR_FALSE,
                changedSinceLastSync: XR_FALSE,
                lastChangeTime: 0,
                isActive: XR_FALSE,
            };
            if xr_succeeded(unsafe { (self.fns.get_bool)(self.session, &gi, &mut st) }) && st.isActive != XR_FALSE {
                any_active.set(true);
                st.currentState != XR_FALSE
            } else {
                false
            }
        };
        let locate = |space: XrSpace| -> (XrPosef, bool, bool) {
            if space == XR_NULL_HANDLE || display_time == 0 {
                return (XrPosef::IDENTITY, false, false);
            }
            let mut loc = XrSpaceLocation {
                ty: XR_TYPE_SPACE_LOCATION,
                next: ptr::null_mut(),
                locationFlags: 0,
                pose: XrPosef::IDENTITY,
            };
            if xr_succeeded(unsafe { (self.fns.locate_space)(space, self.space, display_time, &mut loc) }) {
                let pos_ok = (loc.locationFlags & XR_SPACE_LOCATION_POSITION_VALID_BIT) != 0;
                let ori_ok = (loc.locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT) != 0;
                if pos_ok || ori_ok {
                    any_active.set(true);
                }
                (loc.pose, pos_ok, ori_ok)
            } else {
                (XrPosef::IDENTITY, false, false)
            }
        };

        let (left_x, left_y) = get_v2(a.left_stick);
        let (right_x, right_y) = get_v2(a.right_stick);
        let left_trigger = get_f(a.left_trigger);
        let right_trigger = get_f(a.right_trigger);
        let left_grip = get_f(a.left_grip) > 0.5;
        let right_grip = get_f(a.right_grip) > 0.5;
        let a_btn = get_b(a.btn_a);
        let b_btn = get_b(a.btn_b);
        let a_touch = get_b(a.btn_a_touch);
        let b_touch = get_b(a.btn_b_touch);
        let x_btn = get_b(a.btn_x);
        let y_btn = get_b(a.btn_y);
        let left_stick_click = get_b(a.left_stick_click);
        let right_stick_click = get_b(a.right_stick_click);
        let right_thumbrest = get_b(a.right_thumbrest);
        let menu = get_b(a.btn_menu);
        let (left_pose, left_pos_valid, left_ori_valid) = locate(a.left_space);
        let (right_pose, right_pos_valid, right_aim_valid) = locate(a.right_space);
        let (right_grip_pose, right_pos, right_ori) = locate(a.glove_space);
        let (left_pointer, _, left_pointer_valid) = locate(a.left_pointer_space);
        // The grip anchors the palm; the runtime's pointing frame supplies wrist orientation,
        // independent of the tracking origin of that frame.
        let grips = [
            hand_pose(left_pose, left_pos_valid, left_ori_valid, left_pointer, left_pointer_valid),
            hand_pose(right_grip_pose, right_pos, right_ori, right_pose, right_aim_valid),
        ];
        VrControllerState {
            active: any_active.get(),
            left_x,
            left_y,
            right_x,
            right_y,
            left_trigger,
            right_trigger,
            left_grip,
            right_grip,
            a: a_btn,
            b: b_btn,
            a_touch,
            b_touch,
            x: x_btn,
            y: y_btn,
            left_stick_click,
            right_stick_click,
            right_thumbrest,
            menu,
            grips,
            left_pos: left_pose.position,
            left_pos_valid,
            right_pos: right_pose.position,
            right_pos_valid,
            right_aim_quat: right_pose.orientation,
            right_aim_valid,
            ..Default::default()
        }
    }

    /// Raw grip and aim poses of both controllers at `display_time`. Call after
    /// [`Self::poll_controllers`] in the same frame, which has already synced the actions. Each
    /// entry is (pose, position valid, orientation valid).
    pub fn locate_hands(&self, display_time: XrTime) -> HandPoses {
        let none = (XrPosef::IDENTITY, false, false);
        let Some(ref a) = self.actions else {
            return HandPoses { left_grip: none, left_aim: none, right_grip: none, right_aim: none };
        };
        let locate = |space: XrSpace| -> (XrPosef, bool, bool) {
            if space == XR_NULL_HANDLE || display_time == 0 || !self.session_running {
                return none;
            }
            let mut loc = XrSpaceLocation {
                ty: XR_TYPE_SPACE_LOCATION,
                next: ptr::null_mut(),
                locationFlags: 0,
                pose: XrPosef::IDENTITY,
            };
            if xr_succeeded(unsafe { (self.fns.locate_space)(space, self.space, display_time, &mut loc) }) {
                (
                    loc.pose,
                    (loc.locationFlags & XR_SPACE_LOCATION_POSITION_VALID_BIT) != 0,
                    (loc.locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT) != 0,
                )
            } else {
                none
            }
        };
        HandPoses {
            left_grip: locate(a.left_space),
            left_aim: locate(a.left_pointer_space),
            right_grip: locate(a.glove_space),
            right_aim: locate(a.right_space),
        }
    }

    pub fn end_frame_quad(&mut self, frame: &AcquiredFrame) {
        let Some(q) = self.quad.as_ref().filter(|_| self.quad_visible && self.view_space != XR_NULL_HANDLE) else {
            self.submit_layers(frame.predicted_display_time, &[]);
            return;
        };
        let height = quad_height_m(self.quad_aspect);
        let quad = XrCompositionLayerQuad {
            ty: XR_TYPE_COMPOSITION_LAYER_QUAD,
            next: ptr::null(),
            layerFlags: 0,
            space: self.view_space,
            eyeVisibility: XR_EYE_VISIBILITY_BOTH,
            subImage: XrSwapchainSubImage {
                swapchain: q.handle,
                imageRect: XrRect2Di {
                    offset: XrOffset2Di { x: 0, y: 0 },
                    extent: XrExtent2Di { width: q.width as i32, height: q.height as i32 },
                },
                imageArrayIndex: 0,
            },
            pose: XrPosef {
                orientation: XrQuaternionf::IDENTITY,
                position: XrVector3f { x: 0.0, y: 0.0, z: -QUAD_DISTANCE_M },
            },
            size: XrExtent2Df { width: QUAD_WIDTH_M, height },
        };
        let ptrs = [ptr::from_ref(&quad).cast::<XrCompositionLayerBaseHeader>()];
        self.submit_layers(frame.predicted_display_time, &ptrs);
    }
}

impl Drop for OpenXrSession {
    fn drop(&mut self) {
        unsafe {
            if let Some(mut q) = self.quad.take() {
                q.images.clear();
                if q.handle != XR_NULL_HANDLE {
                    let _ = (self.fns.destroy_swapchain)(q.handle);
                }
            }
            for e in &mut self.eyes {
                e.images.clear();
                if e.handle != XR_NULL_HANDLE {
                    let _ = (self.fns.destroy_swapchain)(e.handle);
                }
            }
            if let Some(a) = self.actions.take() {
                for sp in [a.left_pointer_space, a.glove_space, a.left_space, a.right_space] {
                    if sp != XR_NULL_HANDLE {
                        let _ = (self.fns.destroy_space)(sp);
                    }
                }
                if a.set != XR_NULL_HANDLE {
                    let _ = (self.fns.destroy_action_set)(a.set);
                }
            }
            if self.space != XR_NULL_HANDLE {
                let _ = (self.fns.destroy_space)(self.space);
            }
            if self.view_space != XR_NULL_HANDLE {
                let _ = (self.fns.destroy_space)(self.view_space);
            }
            if self.session != XR_NULL_HANDLE {
                let _ = (self.fns.destroy_session)(self.session);
            }
            if self.instance != XR_NULL_HANDLE {
                let _ = (self.fns.destroy_instance)(self.instance);
            }
            if !self.module.is_null() {
                FreeLibrary(self.module);
            }
        }
    }
}

fn q_mul_xr(a: XrQuaternionf, b: XrQuaternionf) -> XrQuaternionf {
    XrQuaternionf {
        x: a.w * b.x + a.x * b.w + a.y * b.z - a.z * b.y,
        y: a.w * b.y - a.x * b.z + a.y * b.w + a.z * b.x,
        z: a.w * b.z + a.x * b.y - a.y * b.x + a.z * b.w,
        w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z,
    }
}

/// The grip origin with the pointing orientation: the pointer frame when the runtime has one,
/// else the grip's palm axis turned to point forward. `None` without a tracked position and at
/// least one orientation.
fn hand_pose(
    grip: XrPosef,
    position_valid: bool,
    orientation_valid: bool,
    pointer: XrPosef,
    pointer_valid: bool,
) -> Option<XrPosef> {
    if !position_valid || !(orientation_valid || pointer_valid) {
        return None;
    }
    let orientation = if pointer_valid {
        pointer.orientation
    } else {
        // A grip-only runtime reports the palm axis instead of a pointing ray.
        let k = std::f32::consts::FRAC_1_SQRT_2;
        q_mul_xr(grip.orientation, XrQuaternionf { x: -k, y: 0.0, z: 0.0, w: k })
    };
    Some(XrPosef { orientation, position: grip.position })
}

fn xr_path(fns: &Functions, instance: XrInstance, s: &str) -> Option<XrPath> {
    let cs = CString::new(s).ok()?;
    let mut path: XrPath = XR_NULL_PATH;
    let r = unsafe { (fns.string_to_path)(instance, cs.as_ptr(), &mut path) };
    (xr_succeeded(r) && path != XR_NULL_PATH).then_some(path)
}

/// Creates the `victoria_gamepad` action set, its actions and spaces, suggests the bindings of
/// every supported controller profile and attaches the set to the session. Credited to larp-vr
/// (GPL-3.0-or-later, see `docs/credits.md`); frame-controller, eye-gaze and haptic actions are
/// left out.
fn init_controller_actions(fns: &Functions, instance: XrInstance, session: XrSession) -> Result<ControllerActions, String> {
    let mut set_ci = XrActionSetCreateInfo {
        ty: XR_TYPE_ACTION_SET_CREATE_INFO,
        next: ptr::null(),
        actionSetName: [0; 64],
        localizedActionSetName: [0; 128],
        priority: 0,
    };
    copy_cstr(&mut set_ci.actionSetName, b"victoria_gamepad");
    copy_cstr(&mut set_ci.localizedActionSetName, b"Victoria VR Gamepad");
    let mut set: XrActionSet = XR_NULL_HANDLE;
    let r = unsafe { (fns.create_action_set)(instance, &set_ci, &mut set) };
    if !xr_succeeded(r) || set == XR_NULL_HANDLE {
        return Err(format!("xrCreateActionSet failed: {r}"));
    }

    let make_action = |name: &[u8], loc: &[u8], kind: i32| -> Result<XrAction, String> {
        let mut ci = XrActionCreateInfo {
            ty: XR_TYPE_ACTION_CREATE_INFO,
            next: ptr::null(),
            actionName: [0; 64],
            actionType: kind,
            countSubactionPaths: 0,
            subactionPaths: ptr::null(),
            localizedActionName: [0; 128],
        };
        copy_cstr(&mut ci.actionName, name);
        copy_cstr(&mut ci.localizedActionName, loc);
        let mut act: XrAction = XR_NULL_HANDLE;
        let r = unsafe { (fns.create_action)(set, &ci, &mut act) };
        if !xr_succeeded(r) || act == XR_NULL_HANDLE {
            return Err(format!("xrCreateAction({}) failed: {r}", String::from_utf8_lossy(name)));
        }
        Ok(act)
    };

    let make_space = |action: XrAction, label: &str| -> XrSpace {
        let ci = XrActionSpaceCreateInfo {
            ty: XR_TYPE_ACTION_SPACE_CREATE_INFO,
            next: ptr::null(),
            action,
            subactionPath: XR_NULL_PATH,
            poseInActionSpace: XrPosef::IDENTITY,
        };
        let mut sp: XrSpace = XR_NULL_HANDLE;
        let r = unsafe { (fns.create_action_space)(session, &ci, &mut sp) };
        if xr_succeeded(r) && sp != XR_NULL_HANDLE {
            sp
        } else {
            tracing::warn!(label, result = r, "vr: xrCreateActionSpace failed");
            XR_NULL_HANDLE
        }
    };

    let res = (|| -> Result<ControllerActions, String> {
        let left_pose = make_action(b"left_pose", b"Left Hand Pose", XR_ACTION_TYPE_POSE_INPUT)?;
        let right_pose = make_action(b"right_pose", b"Right Hand Aim Pose", XR_ACTION_TYPE_POSE_INPUT)?;
        let left_pointer = make_action(b"left_pointer", b"Left Hand Pointer", XR_ACTION_TYPE_POSE_INPUT).unwrap_or(XR_NULL_HANDLE);
        let left_pointer_space = if left_pointer != XR_NULL_HANDLE { make_space(left_pointer, "left_pointer") } else { XR_NULL_HANDLE };
        let glove_pose = make_action(b"glove_pose", b"Right Hand Grip Pose", XR_ACTION_TYPE_POSE_INPUT).unwrap_or(XR_NULL_HANDLE);
        let glove_space = if glove_pose != XR_NULL_HANDLE { make_space(glove_pose, "glove_pose") } else { XR_NULL_HANDLE };
        let left_space = make_space(left_pose, "left_pose");
        let right_space = make_space(right_pose, "right_pose");
        let a = ControllerActions {
            set,
            left_stick: make_action(b"left_stick", b"Left Stick", XR_ACTION_TYPE_VECTOR2F_INPUT)?,
            right_stick: make_action(b"right_stick", b"Right Stick", XR_ACTION_TYPE_VECTOR2F_INPUT)?,
            left_stick_click: make_action(b"left_stick_click", b"Left Stick Click", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            right_stick_click: make_action(b"right_stick_click", b"Right Stick Click", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            right_thumbrest: make_action(b"right_thumbrest", b"Right Thumbrest Touch", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            left_trigger: make_action(b"left_trigger", b"Left Trigger", XR_ACTION_TYPE_FLOAT_INPUT)?,
            right_trigger: make_action(b"right_trigger", b"Right Trigger", XR_ACTION_TYPE_FLOAT_INPUT)?,
            left_grip: make_action(b"left_grip", b"Left Grip", XR_ACTION_TYPE_FLOAT_INPUT)?,
            right_grip: make_action(b"right_grip", b"Right Grip", XR_ACTION_TYPE_FLOAT_INPUT)?,
            btn_a: make_action(b"btn_a", b"A Button", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            btn_b: make_action(b"btn_b", b"B Button", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            btn_a_touch: make_action(b"btn_a_touch", b"A Button Touch", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            btn_b_touch: make_action(b"btn_b_touch", b"B Button Touch", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            btn_x: make_action(b"btn_x", b"X Button", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            btn_y: make_action(b"btn_y", b"Y Button", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            btn_menu: make_action(b"btn_menu", b"Menu Button", XR_ACTION_TYPE_BOOLEAN_INPUT)?,
            left_pose,
            right_pose,
            left_space,
            right_space,
            left_pointer,
            left_pointer_space,
            glove_pose,
            glove_space,
        };

        let suggest = |profile: &str, pairs: &[(XrAction, &str)]| -> bool {
            let Some(prof_path) = xr_path(fns, instance, profile) else { return false };
            let mut bindings: Vec<XrActionSuggestedBinding> = pairs
                .iter()
                .filter_map(|&(act, p)| xr_path(fns, instance, p).map(|binding| XrActionSuggestedBinding { action: act, binding }))
                .collect();
            if bindings.is_empty() {
                return false;
            }
            let original = bindings.len();
            if a.glove_space != XR_NULL_HANDLE
                && pairs.iter().any(|(act, _)| *act == a.right_pose)
                && let Some(binding) = xr_path(fns, instance, "/user/hand/right/input/grip/pose")
            {
                bindings.push(XrActionSuggestedBinding { action: a.glove_pose, binding });
            }
            let with_grips = bindings.len();
            if a.left_pointer_space != XR_NULL_HANDLE
                && pairs.iter().any(|(act, _)| *act == a.left_pose)
                && let Some(binding) = xr_path(fns, instance, "/user/hand/left/input/aim/pose")
            {
                bindings.push(XrActionSuggestedBinding { action: a.left_pointer, binding });
            }
            let mut info = XrInteractionProfileSuggestedBinding {
                ty: XR_TYPE_INTERACTION_PROFILE_SUGGESTED_BINDING,
                next: ptr::null(),
                interactionProfile: prof_path,
                countSuggestedBindings: bindings.len() as u32,
                suggestedBindings: bindings.as_ptr(),
            };
            for count in [bindings.len(), with_grips, original] {
                info.countSuggestedBindings = count as u32;
                if xr_succeeded(unsafe { (fns.suggest_bindings)(instance, &info) }) {
                    return true;
                }
            }
            false
        };

        // Oculus / Meta Quest Touch (Quest 1/2/3/Pro, Rift S, Virtual Desktop, AirLink, Steam Link)
        suggest("/interaction_profiles/oculus/touch_controller", &[
            (a.left_stick, "/user/hand/left/input/thumbstick"),
            (a.right_stick, "/user/hand/right/input/thumbstick"),
            (a.left_stick_click, "/user/hand/left/input/thumbstick/click"),
            (a.right_stick_click, "/user/hand/right/input/thumbstick/click"),
            (a.left_trigger, "/user/hand/left/input/trigger/value"),
            (a.right_trigger, "/user/hand/right/input/trigger/value"),
            (a.left_grip, "/user/hand/left/input/squeeze/value"),
            (a.right_grip, "/user/hand/right/input/squeeze/value"),
            (a.btn_a, "/user/hand/right/input/a/click"),
            (a.btn_b, "/user/hand/right/input/b/click"),
            (a.btn_a_touch, "/user/hand/right/input/a/touch"),
            (a.btn_b_touch, "/user/hand/right/input/b/touch"),
            (a.btn_x, "/user/hand/left/input/x/click"),
            (a.btn_y, "/user/hand/left/input/y/click"),
            (a.btn_menu, "/user/hand/left/input/menu/click"),
            (a.right_thumbrest, "/user/hand/right/input/thumbrest/touch"),
            (a.left_pose, "/user/hand/left/input/grip/pose"),
            (a.right_pose, "/user/hand/right/input/aim/pose"),
        ]);

        // Valve Index Controllers (Knuckles)
        suggest("/interaction_profiles/valve/index_controller", &[
            (a.left_stick, "/user/hand/left/input/thumbstick"),
            (a.right_stick, "/user/hand/right/input/thumbstick"),
            (a.left_stick_click, "/user/hand/left/input/thumbstick/click"),
            (a.right_stick_click, "/user/hand/right/input/thumbstick/click"),
            (a.left_trigger, "/user/hand/left/input/trigger/value"),
            (a.right_trigger, "/user/hand/right/input/trigger/value"),
            (a.left_grip, "/user/hand/left/input/squeeze/value"),
            (a.right_grip, "/user/hand/right/input/squeeze/value"),
            (a.btn_a, "/user/hand/right/input/a/click"),
            (a.btn_b, "/user/hand/right/input/b/click"),
            (a.btn_a_touch, "/user/hand/right/input/a/touch"),
            (a.btn_b_touch, "/user/hand/right/input/b/touch"),
            (a.btn_x, "/user/hand/left/input/a/click"),
            (a.btn_y, "/user/hand/left/input/b/click"),
            (a.right_thumbrest, "/user/hand/right/input/trackpad/touch"),
            (a.left_pose, "/user/hand/left/input/grip/pose"),
            (a.right_pose, "/user/hand/right/input/aim/pose"),
        ]);

        // Windows Mixed Reality / HP Reverb G2
        suggest("/interaction_profiles/microsoft/motion_controller", &[
            (a.left_stick, "/user/hand/left/input/thumbstick"),
            (a.right_stick, "/user/hand/right/input/thumbstick"),
            (a.left_stick_click, "/user/hand/left/input/thumbstick/click"),
            (a.right_stick_click, "/user/hand/right/input/thumbstick/click"),
            (a.left_trigger, "/user/hand/left/input/trigger/value"),
            (a.right_trigger, "/user/hand/right/input/trigger/value"),
            (a.left_grip, "/user/hand/left/input/squeeze/click"),
            (a.right_grip, "/user/hand/right/input/squeeze/click"),
            (a.btn_menu, "/user/hand/left/input/menu/click"),
            (a.btn_b, "/user/hand/right/input/menu/click"),
            (a.right_thumbrest, "/user/hand/right/input/trackpad/touch"),
            (a.left_pose, "/user/hand/left/input/grip/pose"),
            (a.right_pose, "/user/hand/right/input/aim/pose"),
        ]);

        // HTC Vive Wands
        suggest("/interaction_profiles/htc/vive_controller", &[
            (a.left_stick, "/user/hand/left/input/trackpad"),
            (a.right_stick, "/user/hand/right/input/trackpad"),
            (a.left_stick_click, "/user/hand/left/input/trackpad/click"),
            (a.right_stick_click, "/user/hand/right/input/trackpad/click"),
            (a.left_trigger, "/user/hand/left/input/trigger/value"),
            (a.right_trigger, "/user/hand/right/input/trigger/value"),
            (a.left_grip, "/user/hand/left/input/squeeze/click"),
            (a.right_grip, "/user/hand/right/input/squeeze/click"),
            (a.btn_menu, "/user/hand/left/input/menu/click"),
            (a.btn_b, "/user/hand/right/input/menu/click"),
            (a.right_thumbrest, "/user/hand/right/input/trackpad/touch"),
            (a.left_pose, "/user/hand/left/input/grip/pose"),
            (a.right_pose, "/user/hand/right/input/aim/pose"),
        ]);

        // Generic OpenXR Simple Controller fallback (poses + triggers/menu)
        suggest("/interaction_profiles/khr/simple_controller", &[
            (a.left_trigger, "/user/hand/left/input/select/click"),
            (a.right_trigger, "/user/hand/right/input/select/click"),
            (a.btn_menu, "/user/hand/left/input/menu/click"),
            (a.left_pose, "/user/hand/left/input/grip/pose"),
            (a.right_pose, "/user/hand/right/input/aim/pose"),
        ]);

        let attach = XrSessionActionSetsAttachInfo {
            ty: XR_TYPE_SESSION_ACTION_SETS_ATTACH_INFO,
            next: ptr::null(),
            countActionSets: 1,
            actionSets: &a.set,
        };
        let r = unsafe { (fns.attach_action_sets)(session, &attach) };
        if !xr_succeeded(r) {
            for sp in [a.left_pointer_space, a.glove_space, a.left_space, a.right_space] {
                if sp != XR_NULL_HANDLE {
                    let _ = unsafe { (fns.destroy_space)(sp) };
                }
            }
            let _ = unsafe { (fns.destroy_action_set)(set) };
            return Err(format!("xrAttachSessionActionSets failed: {r}"));
        }
        Ok(a)
    })();

    if res.is_err() {
        unsafe {
            let _ = (fns.destroy_action_set)(set);
        }
    }
    res
}

fn copy_cstr(dst: &mut [c_char], src: &[u8]) {
    let n = src.len().min(dst.len().saturating_sub(1));
    for (i, b) in src[..n].iter().enumerate() {
        dst[i] = *b as c_char;
    }
    dst[n] = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn standalone_loader_precedes_system_search_and_respects_explicit_override() {
        let root = PathBuf::from(r"C:\VR standalone");
        let local = root.join("openxr_loader.dll");
        let system_dir = PathBuf::from(r"C:\Windows\System32");
        let system = system_dir.join("openxr_loader.dll");
        let search = PathBuf::from("openxr_loader.dll");
        let override_path = r"D:\Custom loader\openxr_loader.dll";
        let paths = openxr_loader_candidates(Some(" "), Some(root.clone()), Some(system_dir.clone()));
        assert_eq!(&paths[..2], &[local.clone(), system.clone()]);
        let paths = openxr_loader_candidates(Some(override_path), Some(root), Some(system_dir));
        assert_eq!(&paths[..4], &[PathBuf::from(override_path), local, system, search.clone()]);
        assert_eq!(openxr_loader_candidates(None, None, None)[0], search);
    }

    #[test]
    fn quad_keeps_its_aspect_and_clamps_tall_screens() {
        let wide = quad_height_m(16.0 / 9.0);
        assert!((wide - QUAD_WIDTH_M / (16.0 / 9.0)).abs() < 1e-6);
        assert_eq!(quad_height_m(10.0), 0.4);
        assert_eq!(quad_height_m(0.1), 1.45);
        assert_eq!(QUAD_WIDTH_M, 1.45);
        assert_eq!(QUAD_DISTANCE_M, 1.35);
    }

    #[test]
    fn eye_size_follows_the_recommendation_under_the_cap() {
        assert_eq!(eye_size(1440, 1440, 1600, 1600, 2048), (1440, 1600));
        assert_eq!(eye_size(2160, 2160, 2160, 2160, 2048), (2048, 2048));
        assert_eq!(eye_size(3000, 3000, 1500, 3000, 2048), (2048, 1024));
        assert_eq!(eye_size(64, 128, 64, 128, 2048), (256, 256));
    }

    #[test]
    fn hand_pose_keeps_palm_origin_and_uses_pointer_rotation() {
        let mut grip = XrPosef::IDENTITY;
        grip.position.x = 0.24;
        let k = std::f32::consts::FRAC_1_SQRT_2;
        grip.orientation = XrQuaternionf { x: k, y: 0.0, z: 0.0, w: k };
        for pointer_valid in [false, true] {
            let pose = hand_pose(grip, true, true, XrPosef::IDENTITY, pointer_valid).unwrap();
            assert_eq!(pose.position.x, 0.24);
            let fx = -2.0 * (pose.orientation.x * pose.orientation.z + pose.orientation.w * pose.orientation.y);
            let fy = -2.0 * (pose.orientation.y * pose.orientation.z - pose.orientation.w * pose.orientation.x);
            let fz = -(1.0 - 2.0 * (pose.orientation.x * pose.orientation.x + pose.orientation.y * pose.orientation.y));
            assert!(fx.abs() < 0.0001 && fy.abs() < 0.0001 && fz < -0.9999, "forward {fx} {fy} {fz}");
        }
        assert!(hand_pose(grip, false, true, XrPosef::IDENTITY, true).is_none());
        assert!(hand_pose(grip, true, false, XrPosef::IDENTITY, false).is_none());
    }

    #[test]
    fn controller_abi_sizes_match_spec() {
        assert_eq!(size_of::<XrActionSetCreateInfo>(), 216);
        assert_eq!(size_of::<XrActionCreateInfo>(), 224);
        assert_eq!(size_of::<XrActionSuggestedBinding>(), 16);
        assert_eq!(size_of::<XrInteractionProfileSuggestedBinding>(), 40);
        assert_eq!(size_of::<XrSessionActionSetsAttachInfo>(), 32);
        assert_eq!(size_of::<XrActiveActionSet>(), 16);
        assert_eq!(size_of::<XrActionsSyncInfo>(), 32);
        assert_eq!(size_of::<XrActionStateGetInfo>(), 32);
        assert_eq!(size_of::<XrActionStateBoolean>(), 40);
        assert_eq!(size_of::<XrActionStateFloat>(), 40);
        assert_eq!(size_of::<XrActionStateVector2f>(), 48);
        assert_eq!(size_of::<XrActionSpaceCreateInfo>(), 64);
        assert_eq!(size_of::<XrSpaceLocation>(), 56);
    }
}
