#[doc = "Register `CCEM2CNT` reader"]
pub type R = crate::R<Ccem2cntSpec>;
#[doc = "Field `CCCNT` reader - Coulomb Counter EM2 Count Value"]
pub type CccntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Coulomb Counter EM2 Count Value"]
    #[inline(always)]
    pub fn cccnt(&self) -> CccntR {
        CccntR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCEM2CNT")
            .field("cccnt", &self.cccnt())
            .finish()
    }
}
#[doc = "Coulomb Counter EM2 Count Value\n\nYou can [`read`](crate::Reg::read) this register and get [`ccem2cnt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ccem2cntSpec;
impl crate::RegisterSpec for Ccem2cntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccem2cnt::R`](R) reader structure"]
impl crate::Readable for Ccem2cntSpec {}
#[doc = "`reset()` method sets CCEM2CNT to value 0"]
impl crate::Resettable for Ccem2cntSpec {}
