use crate::prelude_::*;

pub const NVAPI_MAX_SIZEOF_I2C_DATA_BUFFER: usize = 4096;
pub const NVAPI_MAX_SIZEOF_I2C_REG_ADDRESS: usize = 4;
pub const NVAPI_DISPLAY_DEVICE_MASK_MAX: usize = 24;
pub const NVAPI_I2C_SPEED_DEPRECATED: u32 = 0xffff;

nvenum! {
    pub enum NV_I2C_SPEED / I2cSpeed {
        NVAPI_I2C_SPEED_DEFAULT / Default = 0,
        NVAPI_I2C_SPEED_3KHZ / _3Khz = 1,
        NVAPI_I2C_SPEED_10KHZ / _10Khz = 2,
        NVAPI_I2C_SPEED_33KHZ / _33Khz = 3,
        NVAPI_I2C_SPEED_100KHZ / _100Khz = 4,
        NVAPI_I2C_SPEED_200KHZ / _200Khz = 5,
        NVAPI_I2C_SPEED_400KHZ / _400Khz = 6,
    }
}

nvenum_display! {
    I2cSpeed => {
        _3Khz = "3 kHz",
        _10Khz = "10 kHz",
        _33Khz = "33 kHz",
        _100Khz = "100 kHz",
        _200Khz = "200 kHz",
        _400Khz = "400 kHz",
        _ = _,
    }
}

nvstruct! {
    /// Used in NvAPI_I2CRead() and NvAPI_I2CWrite()
    #[nv_unchecked]
    pub struct NV_I2C_INFO_V1 {
        /// The structure version.
        pub version: NvVersion,
        /// The Display Mask of the concerned display.
        pub displayMask: u32,
        /// This flag indicates either the DDC port (TRUE) or the communication port
        /// (FALSE) of the concerned display.
        pub bIsDDCPort: u8,
        /// The address of the I2C slave.  The address should be shifted left by one.  Fo
        /// example, the I2C address 0x50, often used for reading EDIDs, would be stored
        /// here as 0xA0.  This matches the position within the byte sent by the master,
        /// the last bit is reserved to specify the read or write direction.
        pub i2cDevAddress: u8,
        #[nv_align(16, usize)]
        pub padding0: [u8; ALIGN],
        /// The I2C target register address.  May be NULL, which indicates no register
        /// address should be sent.
        pub pbI2cRegAddress: *const u8,
        /// The size in bytes of target register address.  If pbI2cRegAddress is NULL, this
        /// field must be 0.
        pub regAddrSize: u32,
        #[nv_align(32, usize)]
        pub padding1: [u8; ALIGN],
        /// The buffer of data which is to be read or written (depending on the command).
        pub pbData: *mut u8,
        /// The size of the data buffer, pbData, to be read or written.
        pub cbSize: u32,
        /// The target speed of the transaction (between 28Kbps to 40Kbps; not guaranteed).
        ///
        /// Deprecated in V2+. Must be set to `NVAPI_I2C_SPEED_DEPRECATED`.
        pub i2cSpeed: u32,
    }
}

nvstruct! {
    /// Used in NvAPI_I2CRead() and NvAPI_I2CWrite()
    #[nv_unchecked]
    pub struct NV_I2C_INFO_V2 {
        /*
        /// Must set `v1.i2cSpeed = NVAPI_I2C_SPEED_DEPRECATED`.
        pub v1: NV_I2C_INFO_V1,
        */
        /// The structure version.
        pub version: NvVersion,
        /// The Display Mask of the concerned display.
        pub displayMask: u32,
        /// This flag indicates either the DDC port (TRUE) or the communication port
        /// (FALSE) of the concerned display.
        pub bIsDDCPort: u8,
        /// The address of the I2C slave.  The address should be shifted left by one.  Fo
        /// example, the I2C address 0x50, often used for reading EDIDs, would be stored
        /// here as 0xA0.  This matches the position within the byte sent by the master,
        /// the last bit is reserved to specify the read or write direction.
        pub i2cDevAddress: u8,
        #[nv_align(16, usize)]
        pub padding0: [u8; ALIGN],
        /// The I2C target register address.  May be NULL, which indicates no register
        /// address should be sent.
        pub pbI2cRegAddress: *const u8,
        /// The size in bytes of target register address.  If pbI2cRegAddress is NULL, this
        /// field must be 0.
        pub regAddrSize: u32,
        #[nv_align(32, usize)]
        pub padding1: [u8; ALIGN],
        /// The buffer of data which is to be read or written (depending on the command).
        pub pbData: *mut u8,
        /// The size of the data buffer, pbData, to be read or written.
        pub cbSize: u32,
        /// Deprecated - must be set to `NVAPI_I2C_SPEED_DEPRECATED`.
        pub i2cSpeed: u32,
        /// The target speed of the transaction in (kHz) (Chosen from the enum `NV_I2C_SPEED`).
        pub i2cSpeedKhz: NV_I2C_SPEED,
        #[nv_align(32, usize)]
        pub padding2: [u8; ALIGN],
    }
}

nvstruct! {
    /// Used in NvAPI_I2CRead() and NvAPI_I2CWrite()
    #[nv_unchecked]
    pub struct NV_I2C_INFO_V3 {
        //pub v2: NV_I2C_INFO_V2,
        /// The structure version.
        pub version: NvVersion,
        /// The Display Mask of the concerned display.
        pub displayMask: u32,
        /// This flag indicates either the DDC port (TRUE) or the communication port
        /// (FALSE) of the concerned display.
        pub bIsDDCPort: u8,
        /// The address of the I2C slave.  The address should be shifted left by one.  Fo
        /// example, the I2C address 0x50, often used for reading EDIDs, would be stored
        /// here as 0xA0.  This matches the position within the byte sent by the master,
        /// the last bit is reserved to specify the read or write direction.
        pub i2cDevAddress: u8,
        #[nv_align(16, usize)]
        pub padding0: [u8; ALIGN],
        /// The I2C target register address.  May be NULL, which indicates no register
        /// address should be sent.
        pub pbI2cRegAddress: *const u8,
        /// The size in bytes of target register address.  If pbI2cRegAddress is NULL, this
        /// field must be 0.
        pub regAddrSize: u32,
        #[nv_align(32, usize)]
        pub padding1: [u8; ALIGN],
        /// The buffer of data which is to be read or written (depending on the command).
        pub pbData: *mut u8,
        /// The size of the data buffer, pbData, to be read or written.
        pub cbSize: u32,
        /// Deprecated - must be set to `NVAPI_I2C_SPEED_DEPRECATED`.
        pub i2cSpeed: u32,
        /// The target speed of the transaction in (kHz) (Chosen from the enum `NV_I2C_SPEED`).
        pub i2cSpeedKhz: NV_I2C_SPEED,
        /// The portid on which device is connected (remember to set bIsPortIdSet if this value is set)
        ///
        /// Optional for pre-Kepler
        pub portId: u8,
        #[nv_align(8, u32)]
        pub padding2: [u8; ALIGN],
        /// set this flag on if and only if portid value is set
        pub bIsPortIdSet: u32,
        #[nv_align(32, usize)]
        pub padding3: [u8; ALIGN],
    }
}

nvversion! { NV_I2C_INFO_V1(1) }
nvversion! { NV_I2C_INFO_V2(2) }
nvversion! { @=NV_I2C_INFO NV_I2C_INFO_V3(3) }

nvapi! {
    pub type NvAPI_I2CReadFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pI2cInfo: *mut NV_I2C_INFO) -> NvAPI_Status;

    /// This function reads the data buffer from the I2C port.
    /// The I2C request must be for a DDC port: pI2cInfo->bIsDDCPort = 1.
    ///
    /// A data buffer size larger than 16 bytes may be rejected if a register address is specified.  In such a case,
    /// NVAPI_ARGUMENT_EXCEED_MAX_SIZE would be returned.
    ///
    /// If a register address is specified (i.e. regAddrSize is positive), then the transaction will be performed in
    /// the combined format described in the I2C specification.  The register address will be written, followed by
    /// reading into the data buffer.
    ///
    /// # Returns
    ///
    /// - `NVAPI_OK`: Completed request
    /// - `NVAPI_ERROR`: Miscellaneous error occurred.
    /// - `NVAPI_HANDLE_INVALIDATED`: Handle passed has been invalidated (see user guide).
    /// - `NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE`: Handle passed is not a physical GPU handle.
    /// - `NVAPI_INCOMPATIBLE_STRUCT_VERSION`: Structure version is not supported.
    /// - `NVAPI_INVALID_ARGUMENT`: argument does not meet specified requirements
    /// - `NVAPI_ARGUMENT_EXCEED_MAX_SIZE`: an argument exceeds the maximum
    pub unsafe fn NvAPI_I2CRead;
}

nvapi! {
    pub type NvAPI_I2CWriteFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pI2cInfo: *mut NV_I2C_INFO) -> NvAPI_Status;

    /// This function writes the data buffer to the I2C port.
    ///
    /// The I2C request must be for a DDC port: pI2cInfo->bIsDDCPort = 1.
    ///
    /// A data buffer size larger than 16 bytes may be rejected if a register address is specified.  In such a case,
    /// NVAPI_ARGUMENT_EXCEED_MAX_SIZE would be returned.
    ///
    /// If a register address is specified (i.e. regAddrSize is positive), then the register address will be written
    /// and the data buffer will immediately follow without a restart.
    ///
    /// # Returns
    ///
    /// - `NVAPI_OK`: Completed request
    /// - `NVAPI_ERROR`: Miscellaneous error occurred.
    /// - `NVAPI_HANDLE_INVALIDATED`: Handle passed has been invalidated (see user guide).
    /// - `NVAPI_EXPECTED_PHYSICAL_GPU_HANDLE`: Handle passed is not a physical GPU handle.
    /// - `NVAPI_INCOMPATIBLE_STRUCT_VERSION`: Structure version is not supported.
    /// - `NVAPI_INVALID_ARGUMENT`: Argument does not meet specified requirements
    /// - `NVAPI_ARGUMENT_EXCEED_MAX_SIZE`: exceeds the maximum
    pub unsafe fn NvAPI_I2CWrite;
}

/// Undocumented API
pub mod undocumented {
    use super::NV_I2C_SPEED;
    use crate::prelude_::*;

    /// V1 EX stamp (`version = 1`, size `0x30` = 48 B).
    pub const NV_I2C_INFO_EX_V1_STAMP: u32 = 0x0001_0030;
    /// V2 EX stamp (`version = 2`, size `0x38` = 56 B).
    pub const NV_I2C_INFO_EX_V2_STAMP: u32 = 0x0002_0038;
    /// V3 EX stamp (`version = 3`, size `0x40` = 64 B).
    pub const NV_I2C_INFO_EX_V3_STAMP: u32 = 0x0003_0040;

    nvstruct! {
        /// V1 EX parameter layout (48 B) accepted by the shared I2C helper
        /// `0x18017D7E0` at exact stamp [`NV_I2C_INFO_EX_V1_STAMP`].
        ///
        /// Matches the classic [`super::NV_I2C_INFO_V1`] wire layout: version +
        /// routing header at +0x00, `pbI2cRegAddress` at +0x10, `pbData` at
        /// +0x20, `cbSize` at +0x28 and `i2cSpeed` at +0x2C.
        #[nv_unchecked]
        pub struct NV_I2C_INFO_EX_V1 {
            /// The structure version.
            pub version: NvVersion,
            /// The Display Mask of the concerned display.
            pub displayMask: u32,
            /// This flag indicates either the DDC port (TRUE) or the communication port
            /// (FALSE) of the concerned display.
            pub bIsDDCPort: u8,
            /// The address of the I2C slave.  The address should be shifted left by one.  Fo
            /// example, the I2C address 0x50, often used for reading EDIDs, would be stored
            /// here as 0xA0.  This matches the position within the byte sent by the master,
            /// the last bit is reserved to specify the read or write direction.
            pub i2cDevAddress: u8,
            #[nv_align(16, usize)]
            pub padding0: [u8; ALIGN],
            /// The I2C target register address.  May be NULL, which indicates no register
            /// address should be sent.
            pub pbI2cRegAddress: *const u8,
            /// The size in bytes of target register address.  If pbI2cRegAddress is NULL, this
            /// field must be 0.
            pub regAddrSize: u32,
            #[nv_align(32, usize)]
            pub padding1: [u8; ALIGN],
            /// The buffer of data which is to be read or written (depending on the command).
            pub pbData: *mut u8,
            /// The size of the data buffer, pbData, to be read or written.
            pub cbSize: u32,
            /// Deprecated - must be set to `NVAPI_I2C_SPEED_DEPRECATED`.
            pub i2cSpeed: u32,
        }
    }

    nvstruct! {
        /// V2 EX parameter layout (56 B) accepted at exact stamp
        /// [`NV_I2C_INFO_EX_V2_STAMP`].  Extends V1 with `i2cSpeedKhz` at
        /// +0x30 and trailing padding to +0x38.
        #[nv_unchecked]
        pub struct NV_I2C_INFO_EX_V2 {
            /// The structure version.
            pub version: NvVersion,
            /// The Display Mask of the concerned display.
            pub displayMask: u32,
            /// This flag indicates either the DDC port (TRUE) or the communication port
            /// (FALSE) of the concerned display.
            pub bIsDDCPort: u8,
            /// The address of the I2C slave.  The address should be shifted left by one.  Fo
            /// example, the I2C address 0x50, often used for reading EDIDs, would be stored
            /// here as 0xA0.  This matches the position within the byte sent by the master,
            /// the last bit is reserved to specify the read or write direction.
            pub i2cDevAddress: u8,
            #[nv_align(16, usize)]
            pub padding0: [u8; ALIGN],
            /// The I2C target register address.  May be NULL, which indicates no register
            /// address should be sent.
            pub pbI2cRegAddress: *const u8,
            /// The size in bytes of target register address.  If pbI2cRegAddress is NULL, this
            /// field must be 0.
            pub regAddrSize: u32,
            #[nv_align(32, usize)]
            pub padding1: [u8; ALIGN],
            /// The buffer of data which is to be read or written (depending on the command).
            pub pbData: *mut u8,
            /// The size of the data buffer, pbData, to be read or written.
            pub cbSize: u32,
            /// Deprecated - must be set to `NVAPI_I2C_SPEED_DEPRECATED`.
            pub i2cSpeed: u32,
            /// The target speed of the transaction in (kHz) (Chosen from the enum `NV_I2C_SPEED`).
            pub i2cSpeedKhz: NV_I2C_SPEED,
            #[nv_align(32, usize)]
            pub padding2: [u8; ALIGN],
        }
    }

    nvstruct! {
        /// V3 EX parameter layout (64 B) accepted at exact stamp
        /// [`NV_I2C_INFO_EX_V3_STAMP`] by helper `0x18017D7E0`.
        ///
        /// Layout verified from the 621.40 helper accesses: `cbSize` at +0x28,
        /// `i2cSpeed` at +0x2C, `i2cSpeedKhz` at +0x30, `portId` at +0x34 and
        /// `bIsPortIdSet` at +0x38.  (The old RE'd `pbRead` field shifted
        /// every field from +0x28 onward and has been removed.)
        #[nv_unchecked]
        pub struct NV_I2C_INFO_EX_V3 {
            /// The structure version.
            pub version: NvVersion,
            /// The Display Mask of the concerned display.
            pub displayMask: u32,
            /// This flag indicates either the DDC port (TRUE) or the communication port
            /// (FALSE) of the concerned display.
            pub bIsDDCPort: u8,
            /// The address of the I2C slave.  The address should be shifted left by one.  Fo
            /// example, the I2C address 0x50, often used for reading EDIDs, would be stored
            /// here as 0xA0.  This matches the position within the byte sent by the master,
            /// the last bit is reserved to specify the read or write direction.
            pub i2cDevAddress: u8,
            #[nv_align(16, usize)]
            pub padding0: [u8; ALIGN],
            /// The I2C target register address.  May be NULL, which indicates no register
            /// address should be sent.
            pub pbI2cRegAddress: *const u8,
            /// The size in bytes of target register address.  If pbI2cRegAddress is NULL, this
            /// field must be 0.
            pub regAddrSize: u32,
            #[nv_align(32, usize)]
            pub padding1: [u8; ALIGN],
            /// The buffer of data which is to be read or written (depending on the command).
            pub pbData: *mut u8,
            /// The size of the data buffer, pbData, to be read or written.
            pub cbSize: u32,
            /// Deprecated - must be set to `NVAPI_I2C_SPEED_DEPRECATED`.
            pub i2cSpeed: u32,
            /// The target speed of the transaction in (kHz) (Chosen from the enum `NV_I2C_SPEED`).
            pub i2cSpeedKhz: NV_I2C_SPEED,
            /// The portid on which device is connected (remember to set bIsPortIdSet if this value is set)
            ///
            /// Optional for pre-Kepler
            pub portId: u8,
            #[nv_align(8, u32)]
            pub padding2: [u8; ALIGN],
            /// set this flag on if and only if portid value is set
            pub bIsPortIdSet: u32,
            #[nv_align(32, usize)]
            pub padding3: [u8; ALIGN],
        }
    }

    nvversion! { @NV_I2C_INFO_EX_V1(1) = 0x30 }
    nvversion! { @NV_I2C_INFO_EX_V2(2) = 0x38 }
    nvversion! { @=NV_I2C_INFO_EX NV_I2C_INFO_EX_V3(3) = 0x40 }

    nvapi! {
        pub type NvAPI_I2CReadExFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pI2cInfo: *mut NV_I2C_INFO_EX, pData: *mut u32) -> NvAPI_Status;

        /// Undocumented function. `pData` is often `{ 1, 0 }`?
        ///
        /// # VERSION GATE (Windows 621.40 handlers `0x1801BF460` -> helper `0x18017D7E0`)
        ///
        /// The shared helper accepts exact stamps `0x10030` (V1, 48 B),
        /// `0x20038` (V2, 56 B) and `0x30040` (V3, 64 B); any other stamp
        /// returns `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. The V3 layout
        /// matches the handler (`cbSize@0x28`, `i2cSpeed@0x2C`,
        /// `i2cSpeedKhz@0x30`, `portId@0x34`, `bIsPortIdSet@0x38`).
        pub unsafe fn NvAPI_I2CReadEx;
    }

    nvapi! {
        pub type NvAPI_I2CWriteExFn = extern "C" fn(hPhysicalGpu: NvPhysicalGpuHandle, pI2cInfo: *mut NV_I2C_INFO_EX, pData: *mut u32) -> NvAPI_Status;

        /// Undocumented function. `pData` is often `{ 1, 0 }`?
        ///
        /// # VERSION GATE (Windows 621.40 handlers `0x1801BF8B0` -> helper `0x18017D7E0`)
        ///
        /// Same stamp ladder as [`NvAPI_I2CReadEx`]: exact `0x10030` (V1,
        /// 48 B), `0x20038` (V2, 56 B), `0x30040` (V3, 64 B); other stamps
        /// return `NVAPI_INCOMPATIBLE_STRUCT_VERSION (-9)`. Direction is
        /// carried by this entry point, not by a struct field.
        pub unsafe fn NvAPI_I2CWriteEx;
    }
}

pub mod driver_v1 {
    //! The I2C Ex handlers' REAL struct family on the live R610 driver
    //! (RE'd from the loaded nvapi64_impl.dll handler, RVA 0x1bcf70): the
    //! version gate accepts exactly {0x10030 (V1, 48B), 0x20038 (V2, 56B),
    //! 0x30040 (V3, 64B)} — the classic NV_I2C_INFO layout family, NOT the
    //! 0x10050 stamp seen in an older captured impl build. Field offsets
    //! below are read straight off the handler's accesses.

    #[derive(Copy, Clone, Debug, Default)]
    #[repr(C)]
    pub struct NV_I2C_INFO_DRIVER_V3 {
        /// Must stamp exactly `0x30040` (V3, 64-byte record).
        pub version: u32,
        /// +0x04. DDC routing needs this nonzero (DDC without mask = -5).
        pub display_mask: u32,
        /// +0x08: DDC port flag.
        pub b_is_ddc_port: u8,
        /// +0x09: 7-bit slave address << 1 (bit0 is the R/W bit and is
        /// tested by the handler — keep it 0).
        pub i2c_dev_address: u8,
        pub _pad0: [u8; 6],
        /// +0x10: register address bytes (count in `reg_addr_size`, ≤ 4).
        pub reg_addr_ptr: *const u8,
        /// +0x18.
        pub reg_addr_size: u32,
        pub _pad1: u32,
        /// +0x20: data buffer.
        pub data_ptr: *mut u8,
        /// +0x28: data size (≤ 0x1000).
        pub cb_size: u32,
        /// +0x2C: speed in kHz (≥5000 is divided by 1000 by the handler;
        /// `0xFFFF` would re-interpret +0x30 as an explicit access-mode slot
        /// — do not use). 0 = driver default.
        pub i2c_speed_khz: u32,
        /// +0x30: reserved while +0x2C is a real speed.
        pub _reserved_mode_slot: u32,
        /// +0x34: access port id (V3 field).
        pub port_id: u8,
        pub _pad2: [u8; 3],
        /// +0x38: 1 = route via `port_id` (the handler requires == 1 to
        /// consume it).
        pub b_is_port_id_set: u32,
        /// +0x3C: zero padding to the 64-byte V3 record.
        pub _pad3: u32,
    }

    /// The V3 stamp the live handler validates: `64 | version 3`
    /// (196672 == 0x30040 — same 64-byte footprint as the public
    /// NV_I2C_INFO, plus the V3 port fields at +0x34/+0x38).
    pub const NV_I2C_INFO_DRIVER_V3_STAMP: u32 = 0x3_0040;

    const _: () = assert!(size_of::<NV_I2C_INFO_DRIVER_V3>() == 0x40);
}

#[cfg(test)]
mod i2c_ex_layout_tests {
    use super::undocumented::*;
    use crate::nvapi::StructVersion;
    use core::mem::{offset_of, size_of};

    #[test]
    fn ex_family_sizes_and_stamps() {
        assert_eq!(size_of::<NV_I2C_INFO_EX_V1>(), 0x30);
        assert_eq!(size_of::<NV_I2C_INFO_EX_V2>(), 0x38);
        assert_eq!(size_of::<NV_I2C_INFO_EX_V3>(), 0x40);
        assert_eq!(size_of::<NV_I2C_INFO_EX>(), 0x40);

        assert_eq!(NV_I2C_INFO_EX_V1_STAMP, 0x0001_0030);
        assert_eq!(NV_I2C_INFO_EX_V2_STAMP, 0x0002_0038);
        assert_eq!(NV_I2C_INFO_EX_V3_STAMP, 0x0003_0040);
        assert_eq!(
            <NV_I2C_INFO_EX_V1 as StructVersion<1>>::NVAPI_VERSION.data,
            0x0001_0030
        );
        assert_eq!(
            <NV_I2C_INFO_EX_V2 as StructVersion<2>>::NVAPI_VERSION.data,
            0x0002_0038
        );
        assert_eq!(
            <NV_I2C_INFO_EX_V3 as StructVersion<3>>::NVAPI_VERSION.data,
            0x0003_0040
        );
        // Default alias resolves to V3 with the 0x30040 stamp.
        assert_eq!(NV_I2C_INFO_EX::default().version.data, 0x0003_0040);
    }

    #[test]
    fn ex_v3_layout_matches_handler_offsets() {
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, version), 0x00);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, displayMask), 0x04);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, pbI2cRegAddress), 0x10);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, pbData), 0x20);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, cbSize), 0x28);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, i2cSpeed), 0x2C);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, i2cSpeedKhz), 0x30);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, portId), 0x34);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V3, bIsPortIdSet), 0x38);
    }

    #[test]
    fn ex_v1_v2_layouts_match_classic_family() {
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V1, pbI2cRegAddress), 0x10);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V1, pbData), 0x20);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V1, cbSize), 0x28);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V1, i2cSpeed), 0x2C);

        assert_eq!(offset_of!(NV_I2C_INFO_EX_V2, cbSize), 0x28);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V2, i2cSpeed), 0x2C);
        assert_eq!(offset_of!(NV_I2C_INFO_EX_V2, i2cSpeedKhz), 0x30);
    }
}
