#[repr(C)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    ipversion: Ipversion,
    ctrl: Ctrl,
    _reserved2: [u8; 0x04],
    em01ctrl0: Em01ctrl0,
    em23ctrl0: Em23ctrl0,
    _reserved4: [u8; 0x0c],
    bstctrl: Bstctrl,
    _reserved5: [u8; 0x04],
    bstem01ctrl: Bstem01ctrl,
    bstem23ctrl: Bstem23ctrl,
    _reserved7: [u8; 0x04],
    if_: If,
    ien: Ien,
    status: Status,
    syncbusy: Syncbusy,
    _reserved11: [u8; 0x1c],
    ccctrl: Ccctrl,
    cccalctrl: Cccalctrl,
    cccmd: Cccmd,
    ccem0cnt: Ccem0cnt,
    ccem2cnt: Ccem2cnt,
    ccthr: Ccthr,
    ccif: Ccif,
    ccien: Ccien,
    ccstatus: Ccstatus,
    _reserved20: [u8; 0x0c],
    lock: Lock,
    lockstatus: Lockstatus,
}
impl RegisterBlock {
    #[doc = "0x00 - IPVERSION"]
    #[inline(always)]
    pub const fn ipversion(&self) -> &Ipversion {
        &self.ipversion
    }
    #[doc = "0x04 - Control"]
    #[inline(always)]
    pub const fn ctrl(&self) -> &Ctrl {
        &self.ctrl
    }
    #[doc = "0x0c - EM01 Configurations"]
    #[inline(always)]
    pub const fn em01ctrl0(&self) -> &Em01ctrl0 {
        &self.em01ctrl0
    }
    #[doc = "0x10 - EM23 Configurations"]
    #[inline(always)]
    pub const fn em23ctrl0(&self) -> &Em23ctrl0 {
        &self.em23ctrl0
    }
    #[doc = "0x20 - Boost Control Register"]
    #[inline(always)]
    pub const fn bstctrl(&self) -> &Bstctrl {
        &self.bstctrl
    }
    #[doc = "0x28 - Boost cfg EM01 ctrl"]
    #[inline(always)]
    pub const fn bstem01ctrl(&self) -> &Bstem01ctrl {
        &self.bstem01ctrl
    }
    #[doc = "0x2c - Boost cfg EM23 ctrl"]
    #[inline(always)]
    pub const fn bstem23ctrl(&self) -> &Bstem23ctrl {
        &self.bstem23ctrl
    }
    #[doc = "0x34 - Interrupt Flags"]
    #[inline(always)]
    pub const fn if_(&self) -> &If {
        &self.if_
    }
    #[doc = "0x38 - Interrupt Enable"]
    #[inline(always)]
    pub const fn ien(&self) -> &Ien {
        &self.ien
    }
    #[doc = "0x3c - DCDC Status Register"]
    #[inline(always)]
    pub const fn status(&self) -> &Status {
        &self.status
    }
    #[doc = "0x40 - Syncbusy Status Register"]
    #[inline(always)]
    pub const fn syncbusy(&self) -> &Syncbusy {
        &self.syncbusy
    }
    #[doc = "0x60 - Coulomb Counter Control Register"]
    #[inline(always)]
    pub const fn ccctrl(&self) -> &Ccctrl {
        &self.ccctrl
    }
    #[doc = "0x64 - Coulomb Counter Calibration Control"]
    #[inline(always)]
    pub const fn cccalctrl(&self) -> &Cccalctrl {
        &self.cccalctrl
    }
    #[doc = "0x68 - Coulomb Counter Command Register"]
    #[inline(always)]
    pub const fn cccmd(&self) -> &Cccmd {
        &self.cccmd
    }
    #[doc = "0x6c - Coulomb Counter EM0 Count Value"]
    #[inline(always)]
    pub const fn ccem0cnt(&self) -> &Ccem0cnt {
        &self.ccem0cnt
    }
    #[doc = "0x70 - Coulomb Counter EM2 Count Value"]
    #[inline(always)]
    pub const fn ccem2cnt(&self) -> &Ccem2cnt {
        &self.ccem2cnt
    }
    #[doc = "0x74 - Coulomb Counter Threshold Reg"]
    #[inline(always)]
    pub const fn ccthr(&self) -> &Ccthr {
        &self.ccthr
    }
    #[doc = "0x78 - Coulomb Counter Interrupt Flag"]
    #[inline(always)]
    pub const fn ccif(&self) -> &Ccif {
        &self.ccif
    }
    #[doc = "0x7c - Coulomb Counter Interrupt Enable"]
    #[inline(always)]
    pub const fn ccien(&self) -> &Ccien {
        &self.ccien
    }
    #[doc = "0x80 - Coulomb Counter Status"]
    #[inline(always)]
    pub const fn ccstatus(&self) -> &Ccstatus {
        &self.ccstatus
    }
    #[doc = "0x90 - No Description"]
    #[inline(always)]
    pub const fn lock(&self) -> &Lock {
        &self.lock
    }
    #[doc = "0x94 - No Description"]
    #[inline(always)]
    pub const fn lockstatus(&self) -> &Lockstatus {
        &self.lockstatus
    }
}
#[doc = "IPVERSION (r) register accessor: IPVERSION\n\nYou can [`read`](crate::Reg::read) this register and get [`ipversion::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ipversion`] module"]
#[doc(alias = "IPVERSION")]
pub type Ipversion = crate::Reg<ipversion::IpversionSpec>;
#[doc = "IPVERSION"]
pub mod ipversion;
#[doc = "CTRL (rw) register accessor: Control\n\nYou can [`read`](crate::Reg::read) this register and get [`ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ctrl`] module"]
#[doc(alias = "CTRL")]
pub type Ctrl = crate::Reg<ctrl::CtrlSpec>;
#[doc = "Control"]
pub mod ctrl;
#[doc = "EM01CTRL0 (rw) register accessor: EM01 Configurations\n\nYou can [`read`](crate::Reg::read) this register and get [`em01ctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em01ctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em01ctrl0`] module"]
#[doc(alias = "EM01CTRL0")]
pub type Em01ctrl0 = crate::Reg<em01ctrl0::Em01ctrl0Spec>;
#[doc = "EM01 Configurations"]
pub mod em01ctrl0;
#[doc = "EM23CTRL0 (rw) register accessor: EM23 Configurations\n\nYou can [`read`](crate::Reg::read) this register and get [`em23ctrl0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`em23ctrl0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@em23ctrl0`] module"]
#[doc(alias = "EM23CTRL0")]
pub type Em23ctrl0 = crate::Reg<em23ctrl0::Em23ctrl0Spec>;
#[doc = "EM23 Configurations"]
pub mod em23ctrl0;
#[doc = "BSTCTRL (rw) register accessor: Boost Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`bstctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bstctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bstctrl`] module"]
#[doc(alias = "BSTCTRL")]
pub type Bstctrl = crate::Reg<bstctrl::BstctrlSpec>;
#[doc = "Boost Control Register"]
pub mod bstctrl;
#[doc = "BSTEM01CTRL (rw) register accessor: Boost cfg EM01 ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`bstem01ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bstem01ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bstem01ctrl`] module"]
#[doc(alias = "BSTEM01CTRL")]
pub type Bstem01ctrl = crate::Reg<bstem01ctrl::Bstem01ctrlSpec>;
#[doc = "Boost cfg EM01 ctrl"]
pub mod bstem01ctrl;
#[doc = "BSTEM23CTRL (rw) register accessor: Boost cfg EM23 ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`bstem23ctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bstem23ctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@bstem23ctrl`] module"]
#[doc(alias = "BSTEM23CTRL")]
pub type Bstem23ctrl = crate::Reg<bstem23ctrl::Bstem23ctrlSpec>;
#[doc = "Boost cfg EM23 ctrl"]
pub mod bstem23ctrl;
#[doc = "IF (rw) register accessor: Interrupt Flags\n\nYou can [`read`](crate::Reg::read) this register and get [`if_::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`if_::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@if_`] module"]
#[doc(alias = "IF")]
pub type If = crate::Reg<if_::IfSpec>;
#[doc = "Interrupt Flags"]
pub mod if_;
#[doc = "IEN (rw) register accessor: Interrupt Enable\n\nYou can [`read`](crate::Reg::read) this register and get [`ien::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ien::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ien`] module"]
#[doc(alias = "IEN")]
pub type Ien = crate::Reg<ien::IenSpec>;
#[doc = "Interrupt Enable"]
pub mod ien;
#[doc = "STATUS (r) register accessor: DCDC Status Register\n\nYou can [`read`](crate::Reg::read) this register and get [`status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@status`] module"]
#[doc(alias = "STATUS")]
pub type Status = crate::Reg<status::StatusSpec>;
#[doc = "DCDC Status Register"]
pub mod status;
#[doc = "SYNCBUSY (r) register accessor: Syncbusy Status Register\n\nYou can [`read`](crate::Reg::read) this register and get [`syncbusy::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@syncbusy`] module"]
#[doc(alias = "SYNCBUSY")]
pub type Syncbusy = crate::Reg<syncbusy::SyncbusySpec>;
#[doc = "Syncbusy Status Register"]
pub mod syncbusy;
#[doc = "CCCTRL (rw) register accessor: Coulomb Counter Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`ccctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccctrl`] module"]
#[doc(alias = "CCCTRL")]
pub type Ccctrl = crate::Reg<ccctrl::CcctrlSpec>;
#[doc = "Coulomb Counter Control Register"]
pub mod ccctrl;
#[doc = "CCCALCTRL (rw) register accessor: Coulomb Counter Calibration Control\n\nYou can [`read`](crate::Reg::read) this register and get [`cccalctrl::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cccalctrl::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cccalctrl`] module"]
#[doc(alias = "CCCALCTRL")]
pub type Cccalctrl = crate::Reg<cccalctrl::CccalctrlSpec>;
#[doc = "Coulomb Counter Calibration Control"]
pub mod cccalctrl;
#[doc = "CCCMD (w) register accessor: Coulomb Counter Command Register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cccmd::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@cccmd`] module"]
#[doc(alias = "CCCMD")]
pub type Cccmd = crate::Reg<cccmd::CccmdSpec>;
#[doc = "Coulomb Counter Command Register"]
pub mod cccmd;
#[doc = "CCEM0CNT (r) register accessor: Coulomb Counter EM0 Count Value\n\nYou can [`read`](crate::Reg::read) this register and get [`ccem0cnt::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccem0cnt`] module"]
#[doc(alias = "CCEM0CNT")]
pub type Ccem0cnt = crate::Reg<ccem0cnt::Ccem0cntSpec>;
#[doc = "Coulomb Counter EM0 Count Value"]
pub mod ccem0cnt;
#[doc = "CCEM2CNT (r) register accessor: Coulomb Counter EM2 Count Value\n\nYou can [`read`](crate::Reg::read) this register and get [`ccem2cnt::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccem2cnt`] module"]
#[doc(alias = "CCEM2CNT")]
pub type Ccem2cnt = crate::Reg<ccem2cnt::Ccem2cntSpec>;
#[doc = "Coulomb Counter EM2 Count Value"]
pub mod ccem2cnt;
#[doc = "CCTHR (rw) register accessor: Coulomb Counter Threshold Reg\n\nYou can [`read`](crate::Reg::read) this register and get [`ccthr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccthr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccthr`] module"]
#[doc(alias = "CCTHR")]
pub type Ccthr = crate::Reg<ccthr::CcthrSpec>;
#[doc = "Coulomb Counter Threshold Reg"]
pub mod ccthr;
#[doc = "CCIF (rw) register accessor: Coulomb Counter Interrupt Flag\n\nYou can [`read`](crate::Reg::read) this register and get [`ccif::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccif::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccif`] module"]
#[doc(alias = "CCIF")]
pub type Ccif = crate::Reg<ccif::CcifSpec>;
#[doc = "Coulomb Counter Interrupt Flag"]
pub mod ccif;
#[doc = "CCIEN (rw) register accessor: Coulomb Counter Interrupt Enable\n\nYou can [`read`](crate::Reg::read) this register and get [`ccien::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccien::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccien`] module"]
#[doc(alias = "CCIEN")]
pub type Ccien = crate::Reg<ccien::CcienSpec>;
#[doc = "Coulomb Counter Interrupt Enable"]
pub mod ccien;
#[doc = "CCSTATUS (r) register accessor: Coulomb Counter Status\n\nYou can [`read`](crate::Reg::read) this register and get [`ccstatus::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ccstatus`] module"]
#[doc(alias = "CCSTATUS")]
pub type Ccstatus = crate::Reg<ccstatus::CcstatusSpec>;
#[doc = "Coulomb Counter Status"]
pub mod ccstatus;
#[doc = "LOCK (w) register accessor: No Description\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`lock::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lock`] module"]
#[doc(alias = "LOCK")]
pub type Lock = crate::Reg<lock::LockSpec>;
#[doc = "No Description"]
pub mod lock;
#[doc = "LOCKSTATUS (r) register accessor: No Description\n\nYou can [`read`](crate::Reg::read) this register and get [`lockstatus::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@lockstatus`] module"]
#[doc(alias = "LOCKSTATUS")]
pub type Lockstatus = crate::Reg<lockstatus::LockstatusSpec>;
#[doc = "No Description"]
pub mod lockstatus;
