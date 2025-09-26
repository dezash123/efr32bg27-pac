#[doc = "Register `QK_AR` reader"]
pub type R = crate::R<QkArSpec>;
#[doc = "Field `QK_ALLOW_ENROLL` reader - QK_ALLOW_ENROLL"]
pub type QkAllowEnrollR = crate::BitReader;
#[doc = "Field `QK_ALLOW_START` reader - QK_ALLOW_START"]
pub type QkAllowStartR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - QK_ALLOW_ENROLL"]
    #[inline(always)]
    pub fn qk_allow_enroll(&self) -> QkAllowEnrollR {
        QkAllowEnrollR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - QK_ALLOW_START"]
    #[inline(always)]
    pub fn qk_allow_start(&self) -> QkAllowStartR {
        QkAllowStartR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("QK_AR")
            .field("qk_allow_enroll", &self.qk_allow_enroll())
            .field("qk_allow_start", &self.qk_allow_start())
            .finish()
    }
}
#[doc = "Quiddikey Allow register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_ar::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QkArSpec;
impl crate::RegisterSpec for QkArSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qk_ar::R`](R) reader structure"]
impl crate::Readable for QkArSpec {}
#[doc = "`reset()` method sets QK_AR to value 0"]
impl crate::Resettable for QkArSpec {}
