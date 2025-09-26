#[doc = "Register `QK_SR` reader"]
pub type R = crate::R<QkSrSpec>;
#[doc = "Field `QK_BUSY` reader - QK_BUSY"]
pub type QkBusyR = crate::BitReader;
#[doc = "Field `QK_OK` reader - QK_OK"]
pub type QkOkR = crate::BitReader;
#[doc = "Field `QK_ERROR` reader - QK_ERROR"]
pub type QkErrorR = crate::BitReader;
#[doc = "Field `QK_KO_OR` reader - QK_KO_OR"]
pub type QkKoOrR = crate::BitReader;
#[doc = "Field `QK_CI_IR` reader - QK_CI_IR"]
pub type QkCiIrR = crate::BitReader;
#[doc = "Field `QK_CO_OR` reader - QK_CO_OR"]
pub type QkCoOrR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - QK_BUSY"]
    #[inline(always)]
    pub fn qk_busy(&self) -> QkBusyR {
        QkBusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - QK_OK"]
    #[inline(always)]
    pub fn qk_ok(&self) -> QkOkR {
        QkOkR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - QK_ERROR"]
    #[inline(always)]
    pub fn qk_error(&self) -> QkErrorR {
        QkErrorR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 5 - QK_KO_OR"]
    #[inline(always)]
    pub fn qk_ko_or(&self) -> QkKoOrR {
        QkKoOrR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - QK_CI_IR"]
    #[inline(always)]
    pub fn qk_ci_ir(&self) -> QkCiIrR {
        QkCiIrR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - QK_CO_OR"]
    #[inline(always)]
    pub fn qk_co_or(&self) -> QkCoOrR {
        QkCoOrR::new(((self.bits >> 7) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("QK_SR")
            .field("qk_busy", &self.qk_busy())
            .field("qk_ok", &self.qk_ok())
            .field("qk_error", &self.qk_error())
            .field("qk_ko_or", &self.qk_ko_or())
            .field("qk_ci_ir", &self.qk_ci_ir())
            .field("qk_co_or", &self.qk_co_or())
            .finish()
    }
}
#[doc = "Quiddikey Status register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_sr::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QkSrSpec;
impl crate::RegisterSpec for QkSrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qk_sr::R`](R) reader structure"]
impl crate::Readable for QkSrSpec {}
#[doc = "`reset()` method sets QK_SR to value 0x01"]
impl crate::Resettable for QkSrSpec {
    const RESET_VALUE: u32 = 0x01;
}
