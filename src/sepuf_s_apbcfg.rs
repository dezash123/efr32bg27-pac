#[repr(C)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    qk_cr: QkCr,
    _reserved1: [u8; 0x1c],
    qk_sr: QkSr,
    _reserved2: [u8; 0x04],
    qk_ar: QkAr,
    _reserved3: [u8; 0x18],
    qk_ci: QkCi,
    qk_co: QkCo,
    _reserved5: [u8; 0x90],
    qk_if_sr: QkIfSr,
    _reserved6: [u8; 0x1c],
    qk_ver: QkVer,
}
impl RegisterBlock {
    #[doc = "0x00 - Quiddikey Control register"]
    #[inline(always)]
    pub const fn qk_cr(&self) -> &QkCr {
        &self.qk_cr
    }
    #[doc = "0x20 - Quiddikey Status register"]
    #[inline(always)]
    pub const fn qk_sr(&self) -> &QkSr {
        &self.qk_sr
    }
    #[doc = "0x28 - Quiddikey Allow register"]
    #[inline(always)]
    pub const fn qk_ar(&self) -> &QkAr {
        &self.qk_ar
    }
    #[doc = "0x44 - Quiddikey Code Input register"]
    #[inline(always)]
    pub const fn qk_ci(&self) -> &QkCi {
        &self.qk_ci
    }
    #[doc = "0x48 - Quiddikey Code Output register"]
    #[inline(always)]
    pub const fn qk_co(&self) -> &QkCo {
        &self.qk_co
    }
    #[doc = "0xdc - Quiddikey Interface Status register"]
    #[inline(always)]
    pub const fn qk_if_sr(&self) -> &QkIfSr {
        &self.qk_if_sr
    }
    #[doc = "0xfc - Quiddikey Version register"]
    #[inline(always)]
    pub const fn qk_ver(&self) -> &QkVer {
        &self.qk_ver
    }
}
#[doc = "QK_CR (w) register accessor: Quiddikey Control register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qk_cr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qk_cr`] module"]
#[doc(alias = "QK_CR")]
pub type QkCr = crate::Reg<qk_cr::QkCrSpec>;
#[doc = "Quiddikey Control register"]
pub mod qk_cr;
#[doc = "QK_SR (r) register accessor: Quiddikey Status register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_sr::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qk_sr`] module"]
#[doc(alias = "QK_SR")]
pub type QkSr = crate::Reg<qk_sr::QkSrSpec>;
#[doc = "Quiddikey Status register"]
pub mod qk_sr;
#[doc = "QK_AR (r) register accessor: Quiddikey Allow register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_ar::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qk_ar`] module"]
#[doc(alias = "QK_AR")]
pub type QkAr = crate::Reg<qk_ar::QkArSpec>;
#[doc = "Quiddikey Allow register"]
pub mod qk_ar;
#[doc = "QK_CI (w) register accessor: Quiddikey Code Input register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qk_ci::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qk_ci`] module"]
#[doc(alias = "QK_CI")]
pub type QkCi = crate::Reg<qk_ci::QkCiSpec>;
#[doc = "Quiddikey Code Input register"]
pub mod qk_ci;
#[doc = "QK_CO (r) register accessor: Quiddikey Code Output register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_co::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qk_co`] module"]
#[doc(alias = "QK_CO")]
pub type QkCo = crate::Reg<qk_co::QkCoSpec>;
#[doc = "Quiddikey Code Output register"]
pub mod qk_co;
#[doc = "QK_IF_SR (rw) register accessor: Quiddikey Interface Status register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_if_sr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qk_if_sr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qk_if_sr`] module"]
#[doc(alias = "QK_IF_SR")]
pub type QkIfSr = crate::Reg<qk_if_sr::QkIfSrSpec>;
#[doc = "Quiddikey Interface Status register"]
pub mod qk_if_sr;
#[doc = "QK_VER (r) register accessor: Quiddikey Version register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_ver::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@qk_ver`] module"]
#[doc(alias = "QK_VER")]
pub type QkVer = crate::Reg<qk_ver::QkVerSpec>;
#[doc = "Quiddikey Version register"]
pub mod qk_ver;
