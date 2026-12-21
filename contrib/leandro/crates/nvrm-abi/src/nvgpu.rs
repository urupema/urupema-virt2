// SPDX-License-Identifier: MIT
// SPDX-FileCopyrightText: 2026 Silas Müller <github@silasmueller.de>
// SPDX-FileCopyrightText: 2026 Universität Stuttgart, IKR
//! Hand-written NVIDIA RM definitions that the generated bindings do not carry:
//! frontend escape numbers, ioctl parameter layouts, and `hi:lo` bitfields.
//!
//! Every value is taken from the vendored driver sources
//! (`vendor/open-gpu-kernel-modules`, 615.71.09) unless noted otherwise.
//! The black-box contract lives in `tests/nvgpu_api.rs`.

use crate::sys;

/// A `hi:lo` bitfield inside a 32-bit word, stored as a shift and an
/// unshifted mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drf {
    /// Position of the lowest bit.
    pub shift: u32,
    /// Field mask before shifting.
    pub mask: u32,
}

impl Drf {
    /// Field spanning bits `hi` down to `lo`, as written in NVIDIA headers.
    pub const fn hi_lo(hi: u32, lo: u32) -> Self {
        assert!(lo <= hi && hi < 32);
        Self {
            shift: lo,
            mask: u32::MAX >> (31 - (hi - lo)),
        }
    }

    /// Field given by its lowest bit and unshifted mask.
    pub const fn shift_mask(shift: u32, mask: u32) -> Self {
        Self { shift, mask }
    }

    /// `v`, truncated to the field width, at the field position.
    pub const fn set(self, v: u32) -> u32 {
        (v & self.mask) << self.shift
    }

    /// The field value extracted from `word`.
    pub const fn get(self, word: u32) -> u32 {
        (word >> self.shift) & self.mask
    }

    /// `word` with the field replaced by `v`.
    pub const fn put(self, word: u32, v: u32) -> u32 {
        (word & !(self.mask << self.shift)) | self.set(v)
    }
}

// kernel-open/common/inc/nv-ioctl-numbers.h and nv-ioctl-numa.h.
/// First frontend escape number.
pub const NV_IOCTL_BASE: u32 = 200;
/// Enumerate GPUs; the argument is an array of `nv_ioctl_card_info_t`.
pub const NV_ESC_CARD_INFO: u32 = NV_IOCTL_BASE;
/// Bind a per-GPU FD to a control FD.
pub const NV_ESC_REGISTER_FD: u32 = NV_IOCTL_BASE + 1;
/// Register an OS event FD.
pub const NV_ESC_ALLOC_OS_EVENT: u32 = NV_IOCTL_BASE + 6;
/// Release an OS event FD.
pub const NV_ESC_FREE_OS_EVENT: u32 = NV_IOCTL_BASE + 7;
/// Compare user and kernel RM API versions.
pub const NV_ESC_CHECK_VERSION_STR: u32 = NV_IOCTL_BASE + 10;
/// Attach GPUs to an FD; the argument is an array of `u32` GPU IDs.
pub const NV_ESC_ATTACH_GPUS_TO_FD: u32 = NV_IOCTL_BASE + 12;
/// Query or set system parameters.
pub const NV_ESC_SYS_PARAMS: u32 = NV_IOCTL_BASE + 14;
/// Query per-device NUMA memory.
pub const NV_ESC_NUMA_INFO: u32 = NV_IOCTL_BASE + 15;
/// Wait for an asynchronous device open.
pub const NV_ESC_WAIT_OPEN_COMPLETE: u32 = NV_IOCTL_BASE + 18;

/// RM memory address spaces (`ADDR_*` in `g_mem_desc_nvoc.h`).
pub mod addr_space {
    /// `ADDR_UNKNOWN`
    pub const UNKNOWN: u32 = 0;
    /// `ADDR_SYSMEM`: system memory.
    pub const SYSMEM: u32 = 1;
    /// `ADDR_FBMEM`: GPU framebuffer.
    pub const FBMEM: u32 = 2;
    /// `ADDR_REGMEM`: register space.
    pub const REGMEM: u32 = 3;
    /// `ADDR_VIRTUAL`: virtual addresses only.
    pub const VIRTUAL: u32 = 4;
}

/// `nv_ioctl_register_fd_t` (nv-ioctl.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct IoctlRegisterFd {
    /// Control FD of the same client.
    pub ctl_fd: i32,
}

/// `nv_offline_addresses_t` (nv-ioctl-numa.h).
#[repr(C, align(8))]
#[derive(Clone, Copy, Debug)]
pub struct IoctlNumaOfflineAddresses {
    /// `NV_IOCTL_NUMA_INFO_MAX_OFFLINE_ADDRESSES` entries.
    pub addresses: [u64; 64],
    /// Valid entries in `addresses`.
    pub num_entries: u32,
}

/// `nv_ioctl_numa_info_t` (nv-ioctl-numa.h).
#[repr(C, align(8))]
#[derive(Clone, Copy, Debug)]
pub struct IoctlNumaInfo {
    pub nid: i32,
    pub status: i32,
    pub memblock_size: u64,
    pub numa_mem_addr: u64,
    pub numa_mem_size: u64,
    pub use_auto_online: u8,
    pub offline_addresses: IoctlNumaOfflineAddresses,
}

/// `nv_ioctl_alloc_os_event_t` (nv-ioctl.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct IoctlAllocOsEvent {
    pub h_client: u32,
    pub h_device: u32,
    /// Event FD; translated between guest and host.
    pub fd: u32,
    pub status: u32,
}

/// `nv_ioctl_free_os_event_t` (nv-ioctl.h).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
pub struct IoctlFreeOsEvent {
    pub h_client: u32,
    pub h_device: u32,
    /// Event FD; translated between guest and host.
    pub fd: u32,
    pub status: u32,
}

/// `nv_ioctl_nvos33_parameters_with_fd` (nv-unix-nvos-params-wrappers.h):
/// a map-memory request followed by the target FD. The C struct inherits the
/// 8-byte alignment of the parameters, so it ends in four padding bytes.
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Nvos33WithFd {
    pub params: sys::NVOS33_PARAMETERS,
    pub fd: i32,
    _pad: u32,
}

impl Nvos33WithFd {
    /// Wrap `params` with `fd`, zeroing the trailing padding.
    pub const fn new(params: sys::NVOS33_PARAMETERS, fd: i32) -> Self {
        Self {
            params,
            fd,
            _pad: 0,
        }
    }
}

/// `nv_ioctl_nvos02_parameters_with_fd` (nv-unix-nvos-params-wrappers.h):
/// an alloc-memory request followed by an FD, padded like [`Nvos33WithFd`].
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Nvos02WithFd {
    pub params: sys::NVOS02_PARAMETERS,
    pub fd: i32,
    _pad: u32,
}

/// Escapes whose parameters carry a file descriptor that must be translated.
pub const ESCAPES_WITH_FD: [u32; 4] = [
    NV_ESC_ALLOC_OS_EVENT,
    NV_ESC_FREE_OS_EVENT,
    sys::NV_ESC_RM_ALLOC_MEMORY,
    sys::NV_ESC_RM_MAP_MEMORY,
];

// Layout arithmetic from the C declarations above (LP64).
const _: () = {
    use std::mem::{offset_of, size_of};
    assert!(size_of::<IoctlRegisterFd>() == 4);
    assert!(size_of::<IoctlAllocOsEvent>() == 16);
    assert!(size_of::<IoctlFreeOsEvent>() == 16);
    assert!(size_of::<IoctlNumaOfflineAddresses>() == 520);
    assert!(offset_of!(IoctlNumaInfo, use_auto_online) == 32);
    assert!(offset_of!(IoctlNumaInfo, offline_addresses) == 40);
    assert!(size_of::<IoctlNumaInfo>() == 560);
    assert!(size_of::<sys::NVOS33_PARAMETERS>() % 8 == 0);
    assert!(size_of::<sys::NVOS02_PARAMETERS>() % 8 == 0);
    assert!(size_of::<Nvos33WithFd>() == size_of::<sys::NVOS33_PARAMETERS>() + 8);
    assert!(size_of::<Nvos02WithFd>() == size_of::<sys::NVOS02_PARAMETERS>() + 8);
};

/// `NVOS33_FLAGS_*` for map-memory requests (nvos.h).
pub mod nvos33_flags {
    use super::Drf;

    pub const ACCESS: Drf = Drf::hi_lo(1, 0);
    pub const ACCESS_READ_WRITE: u32 = 0;
    pub const ACCESS_READ_ONLY: u32 = 1;
    pub const ACCESS_WRITE_ONLY: u32 = 2;

    pub const PERSISTENT: Drf = Drf::hi_lo(4, 4);
    pub const PERSISTENT_DISABLE: u32 = 0;
    pub const PERSISTENT_ENABLE: u32 = 1;

    pub const SKIP_SIZE_CHECK: Drf = Drf::hi_lo(8, 8);
    pub const SKIP_SIZE_CHECK_DISABLE: u32 = 0;
    pub const SKIP_SIZE_CHECK_ENABLE: u32 = 1;

    /// Whether the map target address is a client or user address.
    pub const MEM_SPACE: Drf = Drf::hi_lo(14, 14);
    pub const MEM_SPACE_CLIENT: u32 = 0;
    pub const MEM_SPACE_USER: u32 = 1;

    pub const MAPPING: Drf = Drf::hi_lo(16, 15);
    pub const MAPPING_DEFAULT: u32 = 0;
    pub const MAPPING_DIRECT: u32 = 1;
    pub const MAPPING_REFLECTED: u32 = 2;

    pub const FIFO_MAPPING: Drf = Drf::hi_lo(17, 17);
    pub const FIFO_MAPPING_DEFAULT: u32 = 0;
    pub const FIFO_MAPPING_ENABLE: u32 = 1;

    pub const MAP_FIXED: Drf = Drf::hi_lo(18, 18);
    pub const MAP_FIXED_DISABLE: u32 = 0;
    pub const MAP_FIXED_ENABLE: u32 = 1;

    pub const RESERVE_ON_UNMAP: Drf = Drf::hi_lo(19, 19);
    pub const RESERVE_ON_UNMAP_DISABLE: u32 = 0;
    pub const RESERVE_ON_UNMAP_ENABLE: u32 = 1;

    pub const BUS: Drf = Drf::hi_lo(21, 20);
    pub const BUS_DEFAULT: u32 = 0;
    pub const BUS_COHERENT_LINK: u32 = 1;
    pub const BUS_PCIE: u32 = 2;

    pub const OS_DESCRIPTOR: Drf = Drf::hi_lo(22, 22);
    pub const OS_DESCRIPTOR_DISABLE: u32 = 0;
    pub const OS_DESCRIPTOR_ENABLE: u32 = 1;

    pub const CACHING_TYPE: Drf = Drf::hi_lo(25, 23);
    pub const CACHING_TYPE_CACHED: u32 = 0;
    pub const CACHING_TYPE_UNCACHED: u32 = 1;
    pub const CACHING_TYPE_WRITECOMBINED: u32 = 2;
    pub const CACHING_TYPE_WRITEBACK: u32 = 5;
    pub const CACHING_TYPE_DEFAULT: u32 = 6;
    pub const CACHING_TYPE_UNCACHED_WEAK: u32 = 7;

    pub const ALLOW_MAPPING_ON_HCC: Drf = Drf::hi_lo(26, 26);
    pub const ALLOW_MAPPING_ON_HCC_NO: u32 = 0;
    pub const ALLOW_MAPPING_ON_HCC_YES: u32 = 1;
}

/// `NVOS46_FLAGS_*` for DMA map requests (nvos.h).
pub mod nvos46_flags {
    use super::Drf;

    pub const ACCESS: Drf = Drf::hi_lo(1, 0);
    pub const ACCESS_READ_WRITE: u32 = 0;
    pub const ACCESS_READ_ONLY: u32 = 1;
    pub const ACCESS_WRITE_ONLY: u32 = 2;

    pub const PAGE_KIND: Drf = Drf::hi_lo(3, 3);
    pub const PAGE_KIND_PHYSICAL: u32 = 0;
    pub const PAGE_KIND_VIRTUAL: u32 = 1;

    pub const CACHE_SNOOP: Drf = Drf::hi_lo(4, 4);
    pub const CACHE_SNOOP_DISABLE: u32 = 0;
    pub const CACHE_SNOOP_ENABLE: u32 = 1;

    pub const KERNEL_MAPPING: Drf = Drf::hi_lo(5, 5);
    pub const KERNEL_MAPPING_NONE: u32 = 0;

    pub const SHADER_ACCESS: Drf = Drf::hi_lo(7, 6);
    pub const SHADER_ACCESS_DEFAULT: u32 = 0;
    pub const SHADER_ACCESS_READ_ONLY: u32 = 1;
    pub const SHADER_ACCESS_WRITE_ONLY: u32 = 2;
    pub const SHADER_ACCESS_READ_WRITE: u32 = 3;

    pub const PAGE_SIZE: Drf = Drf::hi_lo(11, 8);
    pub const PAGE_SIZE_DEFAULT: u32 = 0;
    pub const PAGE_SIZE_4KB: u32 = 1;
    pub const PAGE_SIZE_BIG: u32 = 2;
    pub const PAGE_SIZE_BOTH: u32 = 3;
    pub const PAGE_SIZE_HUGE: u32 = 4;
    pub const PAGE_SIZE_512M: u32 = 5;

    pub const DMA_OFFSET_GROWS: Drf = Drf::hi_lo(14, 14);
    pub const DMA_OFFSET_GROWS_UP: u32 = 0;
    pub const DMA_OFFSET_GROWS_DOWN: u32 = 1;

    pub const DMA_OFFSET_FIXED: Drf = Drf::hi_lo(15, 15);
    pub const DMA_OFFSET_FIXED_FALSE: u32 = 0;
    pub const DMA_OFFSET_FIXED_TRUE: u32 = 1;

    pub const GPU_CACHEABLE: Drf = Drf::hi_lo(18, 17);
    pub const GPU_CACHEABLE_DEFAULT: u32 = 0;
    pub const GPU_CACHEABLE_YES: u32 = 1;
    pub const GPU_CACHEABLE_NO: u32 = 2;

    pub const PAGE_KIND_OVERRIDE: Drf = Drf::hi_lo(19, 19);
    pub const TLB_LOCK: Drf = Drf::hi_lo(28, 28);
    pub const DEFER_TLB_INVALIDATION: Drf = Drf::hi_lo(31, 31);
}

/// `NVOS32_ATTR_*` fields of video-memory allocations (nvos.h).
pub mod nvos32_attr {
    use super::Drf;

    pub const PAGE_SIZE: Drf = Drf::hi_lo(24, 23);
    pub const LOCATION: Drf = Drf::hi_lo(26, 25);
    pub const PHYSICALITY: Drf = Drf::hi_lo(28, 27);
    pub const COHERENCY: Drf = Drf::hi_lo(31, 29);
}

/// `NVOS32_ATTR2_*` fields of video-memory allocations (nvos.h).
pub mod nvos32_attr2 {
    use super::Drf;

    pub const GPU_CACHEABLE: Drf = Drf::hi_lo(3, 2);
    pub const ISO: Drf = Drf::hi_lo(18, 18);
    /// Extended GPU memory. Present in the 580.178.04 headers
    /// (`vendor/nvidia-rm-headers`), absent from 615.71.09.
    pub const USE_EGM: Drf = Drf::hi_lo(24, 24);
    pub const USE_EGM_FALSE: u32 = 0;
    pub const USE_EGM_TRUE: u32 = 1;
}

/// `NVOS02_FLAGS_*` for system-memory allocations (nvos.h).
pub mod nvos02_flags {
    use super::Drf;

    pub const PHYSICALITY: Drf = Drf::hi_lo(7, 4);
    pub const LOCATION: Drf = Drf::hi_lo(11, 8);
    pub const COHERENCY: Drf = Drf::hi_lo(15, 12);
    pub const ALLOC: Drf = Drf::hi_lo(17, 16);
    pub const ALLOC_NONE: u32 = 1;
    pub const GPU_CACHEABLE: Drf = Drf::hi_lo(18, 18);
    pub const MAPPING: Drf = Drf::hi_lo(31, 30);
    pub const MAPPING_NO_MAP: u32 = 1;
}

/// `NVOS04_FLAGS_*` for channel allocation (alloc/alloc_channel.h).
pub mod nvos04_flags {
    use super::Drf;

    pub const CHANNEL_TYPE: Drf = Drf::hi_lo(1, 0);
    pub const VPR: Drf = Drf::hi_lo(2, 2);
    /// Shares bit 2 with `VPR` in the header.
    pub const CC_SECURE: Drf = Drf::hi_lo(2, 2);
    pub const CHANNEL_SKIP_MAP_REFCOUNTING: Drf = Drf::hi_lo(3, 3);
    pub const GROUP_CHANNEL_RUNQUEUE: Drf = Drf::hi_lo(4, 4);
    pub const PRIVILEGED_CHANNEL: Drf = Drf::hi_lo(5, 5);
    pub const DELAY_CHANNEL_SCHEDULING: Drf = Drf::hi_lo(6, 6);
    pub const CHANNEL_DENY_PHYSICAL_MODE_CE: Drf = Drf::hi_lo(7, 7);
    pub const CHANNEL_USERD_INDEX_VALUE: Drf = Drf::hi_lo(10, 8);
    pub const CHANNEL_USERD_INDEX_FIXED: Drf = Drf::hi_lo(11, 11);
    pub const CHANNEL_USERD_INDEX_PAGE_VALUE: Drf = Drf::hi_lo(20, 12);
    pub const CHANNEL_USERD_INDEX_PAGE_FIXED: Drf = Drf::hi_lo(21, 21);
    pub const CHANNEL_DENY_AUTH_LEVEL_PRIV: Drf = Drf::hi_lo(22, 22);
    pub const CHANNEL_SKIP_SCRUBBER: Drf = Drf::hi_lo(23, 23);
    pub const CHANNEL_CLIENT_MAP_FIFO: Drf = Drf::hi_lo(24, 24);
    pub const SET_EVICT_LAST_CE_PREFETCH_CHANNEL: Drf = Drf::hi_lo(25, 25);
    pub const CHANNEL_VGPU_PLUGIN_CONTEXT: Drf = Drf::hi_lo(26, 26);
    pub const CHANNEL_PBDMA_ACQUIRE_TIMEOUT: Drf = Drf::hi_lo(27, 27);
    pub const GROUP_CHANNEL_THREAD: Drf = Drf::hi_lo(29, 28);
    pub const MAP_CHANNEL: Drf = Drf::hi_lo(30, 30);
    pub const SKIP_CTXBUFFER_ALLOC: Drf = Drf::hi_lo(31, 31);
}

/// GPFIFO entries, push-buffer method headers and USERD offsets of the
/// `TURING_CHANNEL_GPFIFO_A` class header `class/clc46f.h`.
pub mod clc46f {
    use super::Drf;

    /// Low push-buffer address bits, in GP entry word 0.
    pub const GP_ENTRY0_GET: Drf = Drf::hi_lo(31, 2);
    /// High push-buffer address bits, in GP entry word 1.
    pub const GP_ENTRY1_GET_HI: Drf = Drf::hi_lo(7, 0);
    /// Push-buffer length in words, in GP entry word 1.
    pub const GP_ENTRY1_LENGTH: Drf = Drf::hi_lo(30, 10);

    /// Method address in dwords.
    pub const DMA_METHOD_ADDRESS: Drf = Drf::hi_lo(11, 0);
    pub const DMA_METHOD_SUBCHANNEL: Drf = Drf::hi_lo(15, 13);
    /// Number of data words that follow the header.
    pub const DMA_METHOD_COUNT: Drf = Drf::hi_lo(28, 16);
    pub const DMA_SEC_OP: Drf = Drf::hi_lo(31, 29);

    pub const SEM_EXECUTE_OPERATION: Drf = Drf::hi_lo(2, 0);
    pub const SEM_EXECUTE_RELEASE_WFI: Drf = Drf::hi_lo(20, 20);
    pub const SEM_EXECUTE_PAYLOAD_SIZE: Drf = Drf::hi_lo(24, 24);
    pub const SEM_EXECUTE_RELEASE_TIMESTAMP: Drf = Drf::hi_lo(25, 25);

    /// Byte offset of `GPGet` in the USERD control area.
    pub const USERD_GP_GET: usize = 0x88;
    /// Byte offset of `GPPut` in the USERD control area.
    pub const USERD_GP_PUT: usize = 0x8c;
}

/// RM status codes (kernel-open/common/inc/nvstatuscodes.h).
pub mod status {
    pub const NV_OK: u32 = 0x00;
    pub const NV_ERR_INSUFFICIENT_PERMISSIONS: u32 = 0x1b;
    pub const NV_ERR_INVALID_ADDRESS: u32 = 0x1e;
    pub const NV_ERR_INVALID_ARGUMENT: u32 = 0x1f;
    pub const NV_ERR_INVALID_CLASS: u32 = 0x22;
    pub const NV_ERR_INVALID_CLIENT: u32 = 0x23;
    pub const NV_ERR_INVALID_COMMAND: u32 = 0x24;
    pub const NV_ERR_INVALID_LIMIT: u32 = 0x2e;
    pub const NV_ERR_INVALID_OBJECT_HANDLE: u32 = 0x33;
    pub const NV_ERR_NOT_SUPPORTED: u32 = 0x56;
    pub const NV_ERR_STATE_IN_USE: u32 = 0x63;
}
