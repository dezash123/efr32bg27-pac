#[doc = "Register `QK_CO` reader"]
pub type R = crate::R<QkCoSpec>;
#[doc = "Field `QK_CO` reader - QK_CO"]
pub type QkCoR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - QK_CO"]
    #[inline(always)]
    pub fn qk_co(&self) -> QkCoR {
        QkCoR::new((self.bits & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("QK_CO")
            .field("qk_co", &self.qk_co())
            .finish()
    }
}
#[doc = "Quiddikey Code Output register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_co::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QkCoSpec;
impl crate::RegisterSpec for QkCoSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qk_co::R`](R) reader structure"]
impl crate::Readable for QkCoSpec {}
#[doc = "`reset()` method sets QK_CO to value 0"]
impl crate::Resettable for QkCoSpec {}
