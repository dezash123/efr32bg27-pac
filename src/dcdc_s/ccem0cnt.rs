#[doc = "Register `CCEM0CNT` reader"]
pub type R = crate::R<Ccem0cntSpec>;
#[doc = "Field `CCCNT` reader - Coulomb Counter EM0 Count Value"]
pub type CccntR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Coulomb Counter EM0 Count Value"]
    #[inline(always)]
    pub fn cccnt(&self) -> CccntR {
        CccntR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCEM0CNT")
            .field("cccnt", &self.cccnt())
            .finish()
    }
}
#[doc = "Coulomb Counter EM0 Count Value\n\nYou can [`read`](crate::Reg::read) this register and get [`ccem0cnt::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ccem0cntSpec;
impl crate::RegisterSpec for Ccem0cntSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccem0cnt::R`](R) reader structure"]
impl crate::Readable for Ccem0cntSpec {}
#[doc = "`reset()` method sets CCEM0CNT to value 0"]
impl crate::Resettable for Ccem0cntSpec {}
