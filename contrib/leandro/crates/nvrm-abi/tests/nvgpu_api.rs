// SPDX-License-Identifier: MIT
// SPDX-FileCopyrightText: 2026 Silas Müller <github@silasmueller.de>
// SPDX-FileCopyrightText: 2026 Universität Stuttgart, IKR
//! Black-box contract for `nvrm_abi::nvgpu`.
//!
//! Expected values are taken from the vendored NVIDIA headers under
//! `vendor/open-gpu-kernel-modules` (615.71.09) and
//! `vendor/nvidia-rm-headers/580.178.04` (NVOS32_ATTR2_USE_EGM only).

use nvrm_abi::nvgpu::*;
use nvrm_abi::sys;
use std::mem::{align_of, offset_of, size_of};

#[test]
fn drf_encodes_header_ranges() {
    let f = Drf::hi_lo(16, 15);
    assert_eq!(
        f,
        Drf {
            shift: 15,
            mask: 0x3
        }
    );
    assert_eq!(Drf::shift_mask(15, 0x3), f);
    assert_eq!(f.set(2), 2 << 15);
    assert_eq!(f.get(0xffff_ffff), 0x3);
    assert_eq!(f.get(2 << 15), 2);
    assert_eq!(f.put(0xffff_ffff, 0), !(0x3 << 15));
    assert_eq!(f.put(0, 1), 1 << 15);
    // Values wider than the field are truncated to it.
    assert_eq!(f.set(0x7), 0x3 << 15);
    assert_eq!(f.put(0, 0x7), 0x3 << 15);
    let full = Drf::hi_lo(31, 0);
    assert_eq!(full.mask, u32::MAX);
    assert_eq!(full.set(u32::MAX), u32::MAX);
    assert_eq!(
        Drf::hi_lo(31, 2),
        Drf {
            shift: 2,
            mask: 0x3fff_ffff
        }
    );
}

#[test]
fn escape_numbers() {
    assert_eq!(NV_IOCTL_BASE, 200);
    assert_eq!(NV_ESC_CARD_INFO, 200);
    assert_eq!(NV_ESC_REGISTER_FD, 201);
    assert_eq!(NV_ESC_ALLOC_OS_EVENT, 206);
    assert_eq!(NV_ESC_FREE_OS_EVENT, 207);
    assert_eq!(NV_ESC_CHECK_VERSION_STR, 210);
    assert_eq!(NV_ESC_ATTACH_GPUS_TO_FD, 212);
    assert_eq!(NV_ESC_SYS_PARAMS, 214);
    assert_eq!(NV_ESC_NUMA_INFO, 215);
    assert_eq!(NV_ESC_WAIT_OPEN_COMPLETE, 218);
    assert_eq!(
        ESCAPES_WITH_FD,
        [
            NV_ESC_ALLOC_OS_EVENT,
            NV_ESC_FREE_OS_EVENT,
            sys::NV_ESC_RM_ALLOC_MEMORY,
            sys::NV_ESC_RM_MAP_MEMORY
        ]
    );
}

#[test]
fn address_spaces() {
    use addr_space::*;
    assert_eq!([UNKNOWN, SYSMEM, FBMEM, REGMEM, VIRTUAL], [0, 1, 2, 3, 4]);
}

#[test]
fn ioctl_layouts() {
    let r = IoctlRegisterFd { ctl_fd: 3 };
    assert_eq!((size_of::<IoctlRegisterFd>(), r.ctl_fd), (4, 3));
    assert_eq!(IoctlRegisterFd::default().ctl_fd, 0);

    for (size, align) in [
        (
            size_of::<IoctlAllocOsEvent>(),
            align_of::<IoctlAllocOsEvent>(),
        ),
        (
            size_of::<IoctlFreeOsEvent>(),
            align_of::<IoctlFreeOsEvent>(),
        ),
    ] {
        assert_eq!((size, align), (16, 4));
    }
    assert_eq!(offset_of!(IoctlAllocOsEvent, status), 12);
    assert_eq!(offset_of!(IoctlFreeOsEvent, fd), 8);
    let e = IoctlAllocOsEvent {
        h_client: 1,
        h_device: 2,
        fd: 3,
        status: 4,
    };
    let f = IoctlFreeOsEvent {
        h_client: 1,
        h_device: 2,
        fd: 3,
        status: 4,
    };
    assert_eq!((e.h_client, f.status), (1, 4));
    let _ = (IoctlAllocOsEvent::default(), IoctlFreeOsEvent::default());

    assert_eq!(size_of::<IoctlNumaOfflineAddresses>(), 520);
    assert_eq!(align_of::<IoctlNumaOfflineAddresses>(), 8);
    assert_eq!(offset_of!(IoctlNumaOfflineAddresses, num_entries), 512);
    assert_eq!(size_of::<IoctlNumaInfo>(), 560);
    assert_eq!(align_of::<IoctlNumaInfo>(), 8);
    assert_eq!(offset_of!(IoctlNumaInfo, status), 4);
    assert_eq!(offset_of!(IoctlNumaInfo, memblock_size), 8);
    assert_eq!(offset_of!(IoctlNumaInfo, numa_mem_addr), 16);
    assert_eq!(offset_of!(IoctlNumaInfo, numa_mem_size), 24);
    assert_eq!(offset_of!(IoctlNumaInfo, use_auto_online), 32);
    assert_eq!(offset_of!(IoctlNumaInfo, offline_addresses), 40);
    let n = IoctlNumaInfo {
        nid: -1,
        status: 0,
        memblock_size: 0,
        numa_mem_addr: 0,
        numa_mem_size: 0,
        use_auto_online: 0,
        offline_addresses: IoctlNumaOfflineAddresses {
            addresses: [0; 64],
            num_entries: 0,
        },
    };
    let _ = format!("{n:?}");
}

#[test]
fn fd_wrappers_append_fd_and_pad_to_eight() {
    assert_eq!(size_of::<sys::NVOS33_PARAMETERS>() % 8, 0);
    assert_eq!(
        offset_of!(Nvos33WithFd, fd),
        size_of::<sys::NVOS33_PARAMETERS>()
    );
    assert_eq!(
        size_of::<Nvos33WithFd>(),
        size_of::<sys::NVOS33_PARAMETERS>() + 8
    );
    assert_eq!(
        offset_of!(Nvos02WithFd, fd),
        size_of::<sys::NVOS02_PARAMETERS>()
    );
    assert_eq!(
        size_of::<Nvos02WithFd>(),
        size_of::<sys::NVOS02_PARAMETERS>() + 8
    );

    let p = sys::NVOS33_PARAMETERS {
        hClient: 7,
        flags: 9,
        ..Default::default()
    };
    let w = Nvos33WithFd::new(p, 5);
    assert_eq!((w.params.hClient, w.params.flags, w.fd), (7, 9, 5));
    let bytes: [u8; size_of::<Nvos33WithFd>()] = unsafe { std::mem::transmute(w) };
    assert!(bytes[size_of::<sys::NVOS33_PARAMETERS>() + 4..]
        .iter()
        .all(|&b| b == 0));
    assert_eq!(Nvos02WithFd::default().fd, 0);
}

#[test]
fn nvos33_flags_match_nvos_h() {
    use nvos33_flags::*;
    let d = Drf::hi_lo;
    assert_eq!(
        [
            ACCESS,
            PERSISTENT,
            SKIP_SIZE_CHECK,
            MEM_SPACE,
            MAPPING,
            FIFO_MAPPING,
            MAP_FIXED
        ],
        [
            d(1, 0),
            d(4, 4),
            d(8, 8),
            d(14, 14),
            d(16, 15),
            d(17, 17),
            d(18, 18)
        ]
    );
    assert_eq!(
        [
            RESERVE_ON_UNMAP,
            BUS,
            OS_DESCRIPTOR,
            CACHING_TYPE,
            ALLOW_MAPPING_ON_HCC
        ],
        [d(19, 19), d(21, 20), d(22, 22), d(25, 23), d(26, 26)]
    );
    assert_eq!(
        [ACCESS_READ_WRITE, ACCESS_READ_ONLY, ACCESS_WRITE_ONLY],
        [0, 1, 2]
    );
    assert_eq!([PERSISTENT_DISABLE, PERSISTENT_ENABLE], [0, 1]);
    assert_eq!([SKIP_SIZE_CHECK_DISABLE, SKIP_SIZE_CHECK_ENABLE], [0, 1]);
    assert_eq!([MEM_SPACE_CLIENT, MEM_SPACE_USER], [0, 1]);
    assert_eq!(
        [MAPPING_DEFAULT, MAPPING_DIRECT, MAPPING_REFLECTED],
        [0, 1, 2]
    );
    assert_eq!([FIFO_MAPPING_DEFAULT, FIFO_MAPPING_ENABLE], [0, 1]);
    assert_eq!([MAP_FIXED_DISABLE, MAP_FIXED_ENABLE], [0, 1]);
    assert_eq!([RESERVE_ON_UNMAP_DISABLE, RESERVE_ON_UNMAP_ENABLE], [0, 1]);
    assert_eq!([BUS_DEFAULT, BUS_COHERENT_LINK, BUS_PCIE], [0, 1, 2]);
    assert_eq!([OS_DESCRIPTOR_DISABLE, OS_DESCRIPTOR_ENABLE], [0, 1]);
    assert_eq!(
        [
            CACHING_TYPE_CACHED,
            CACHING_TYPE_UNCACHED,
            CACHING_TYPE_WRITECOMBINED,
            CACHING_TYPE_WRITEBACK,
            CACHING_TYPE_DEFAULT,
            CACHING_TYPE_UNCACHED_WEAK
        ],
        [0, 1, 2, 5, 6, 7]
    );
    assert_eq!([ALLOW_MAPPING_ON_HCC_NO, ALLOW_MAPPING_ON_HCC_YES], [0, 1]);
}

#[test]
fn nvos46_flags_match_nvos_h() {
    use nvos46_flags::*;
    let d = Drf::hi_lo;
    assert_eq!(
        [
            ACCESS,
            PAGE_KIND,
            CACHE_SNOOP,
            KERNEL_MAPPING,
            SHADER_ACCESS,
            PAGE_SIZE
        ],
        [d(1, 0), d(3, 3), d(4, 4), d(5, 5), d(7, 6), d(11, 8)]
    );
    assert_eq!(
        [
            DMA_OFFSET_GROWS,
            DMA_OFFSET_FIXED,
            GPU_CACHEABLE,
            PAGE_KIND_OVERRIDE
        ],
        [d(14, 14), d(15, 15), d(18, 17), d(19, 19)]
    );
    assert_eq!([TLB_LOCK, DEFER_TLB_INVALIDATION], [d(28, 28), d(31, 31)]);
    assert_eq!(
        [ACCESS_READ_WRITE, ACCESS_READ_ONLY, ACCESS_WRITE_ONLY],
        [0, 1, 2]
    );
    assert_eq!([PAGE_KIND_PHYSICAL, PAGE_KIND_VIRTUAL], [0, 1]);
    assert_eq!([CACHE_SNOOP_DISABLE, CACHE_SNOOP_ENABLE], [0, 1]);
    assert_eq!(KERNEL_MAPPING_NONE, 0);
    assert_eq!(
        [
            SHADER_ACCESS_DEFAULT,
            SHADER_ACCESS_READ_ONLY,
            SHADER_ACCESS_WRITE_ONLY,
            SHADER_ACCESS_READ_WRITE
        ],
        [0, 1, 2, 3]
    );
    assert_eq!(
        [
            PAGE_SIZE_DEFAULT,
            PAGE_SIZE_4KB,
            PAGE_SIZE_BIG,
            PAGE_SIZE_BOTH,
            PAGE_SIZE_HUGE,
            PAGE_SIZE_512M
        ],
        [0, 1, 2, 3, 4, 5]
    );
    assert_eq!([DMA_OFFSET_GROWS_UP, DMA_OFFSET_GROWS_DOWN], [0, 1]);
    assert_eq!([DMA_OFFSET_FIXED_FALSE, DMA_OFFSET_FIXED_TRUE], [0, 1]);
    assert_eq!(
        [GPU_CACHEABLE_DEFAULT, GPU_CACHEABLE_YES, GPU_CACHEABLE_NO],
        [0, 1, 2]
    );
}

#[test]
fn allocation_attribute_fields_match_nvos_h() {
    let d = Drf::hi_lo;
    use nvos32_attr as a;
    assert_eq!(
        [a::PAGE_SIZE, a::LOCATION, a::PHYSICALITY, a::COHERENCY],
        [d(24, 23), d(26, 25), d(28, 27), d(31, 29)]
    );
    use nvos32_attr2 as a2;
    assert_eq!(
        [a2::GPU_CACHEABLE, a2::ISO, a2::USE_EGM],
        [d(3, 2), d(18, 18), d(24, 24)]
    );
    assert_eq!([a2::USE_EGM_FALSE, a2::USE_EGM_TRUE], [0, 1]);

    use nvos02_flags as f;
    assert_eq!(
        [
            f::PHYSICALITY,
            f::LOCATION,
            f::COHERENCY,
            f::ALLOC,
            f::GPU_CACHEABLE,
            f::MAPPING
        ],
        [
            d(7, 4),
            d(11, 8),
            d(15, 12),
            d(17, 16),
            d(18, 18),
            d(31, 30)
        ]
    );
    assert_eq!([f::ALLOC_NONE, f::MAPPING_NO_MAP], [1, 1]);
}

#[test]
fn nvos04_flags_match_alloc_channel_h() {
    use nvos04_flags::*;
    let d = Drf::hi_lo;
    assert_eq!(
        [
            CHANNEL_TYPE,
            VPR,
            CC_SECURE,
            CHANNEL_SKIP_MAP_REFCOUNTING,
            GROUP_CHANNEL_RUNQUEUE,
            PRIVILEGED_CHANNEL,
            DELAY_CHANNEL_SCHEDULING,
            CHANNEL_DENY_PHYSICAL_MODE_CE,
            CHANNEL_USERD_INDEX_VALUE,
            CHANNEL_USERD_INDEX_FIXED,
            CHANNEL_USERD_INDEX_PAGE_VALUE,
        ],
        [
            d(1, 0),
            d(2, 2),
            d(2, 2),
            d(3, 3),
            d(4, 4),
            d(5, 5),
            d(6, 6),
            d(7, 7),
            d(10, 8),
            d(11, 11),
            d(20, 12)
        ]
    );
    assert_eq!(
        [
            CHANNEL_USERD_INDEX_PAGE_FIXED,
            CHANNEL_DENY_AUTH_LEVEL_PRIV,
            CHANNEL_SKIP_SCRUBBER,
            CHANNEL_CLIENT_MAP_FIFO,
            SET_EVICT_LAST_CE_PREFETCH_CHANNEL,
            CHANNEL_VGPU_PLUGIN_CONTEXT,
            CHANNEL_PBDMA_ACQUIRE_TIMEOUT,
            GROUP_CHANNEL_THREAD,
            MAP_CHANNEL,
            SKIP_CTXBUFFER_ALLOC,
        ],
        [
            d(21, 21),
            d(22, 22),
            d(23, 23),
            d(24, 24),
            d(25, 25),
            d(26, 26),
            d(27, 27),
            d(29, 28),
            d(30, 30),
            d(31, 31)
        ]
    );
}

#[test]
fn clc46f_fields_match_class_header() {
    use clc46f::*;
    let d = Drf::hi_lo;
    assert_eq!(
        [GP_ENTRY0_GET, GP_ENTRY1_GET_HI, GP_ENTRY1_LENGTH],
        [d(31, 2), d(7, 0), d(30, 10)]
    );
    assert_eq!(
        [
            DMA_METHOD_ADDRESS,
            DMA_METHOD_SUBCHANNEL,
            DMA_METHOD_COUNT,
            DMA_SEC_OP
        ],
        [d(11, 0), d(15, 13), d(28, 16), d(31, 29)]
    );
    assert_eq!(
        [
            SEM_EXECUTE_OPERATION,
            SEM_EXECUTE_RELEASE_WFI,
            SEM_EXECUTE_PAYLOAD_SIZE,
            SEM_EXECUTE_RELEASE_TIMESTAMP
        ],
        [d(2, 0), d(20, 20), d(24, 24), d(25, 25)]
    );
    assert_eq!((USERD_GP_GET, USERD_GP_PUT), (0x88usize, 0x8cusize));
}

#[test]
fn status_codes_match_nvstatuscodes_h() {
    use status::*;
    assert_eq!(NV_OK, 0);
    assert_eq!(NV_ERR_INSUFFICIENT_PERMISSIONS, 0x1b);
    assert_eq!(NV_ERR_INVALID_ADDRESS, 0x1e);
    assert_eq!(NV_ERR_INVALID_ARGUMENT, 0x1f);
    assert_eq!(NV_ERR_INVALID_CLASS, 0x22);
    assert_eq!(NV_ERR_INVALID_CLIENT, 0x23);
    assert_eq!(NV_ERR_INVALID_COMMAND, 0x24);
    assert_eq!(NV_ERR_INVALID_LIMIT, 0x2e);
    assert_eq!(NV_ERR_INVALID_OBJECT_HANDLE, 0x33);
    assert_eq!(NV_ERR_NOT_SUPPORTED, 0x56);
    assert_eq!(NV_ERR_STATE_IN_USE, 0x63);
}

#[test]
fn status_names_match_the_vendor_codes() {
    assert_eq!(nvrm_abi::status_name(0x24), Some("NV_ERR_INVALID_COMMAND"));
    assert_eq!(nvrm_abi::status_name(0x63), Some("NV_ERR_STATE_IN_USE"));
}
