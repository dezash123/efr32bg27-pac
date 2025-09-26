#[doc = "Register `CC0_ICVALUE` reader"]
pub type R = crate::R<Cc0IcvalueSpec>;
#[doc = "Field `IC` reader - Input Capture Value"]
pub type IcR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - Input Capture Value"]
    #[inline(always)]
    pub fn ic(&self) -> IcR {
        IcR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CC0_ICVALUE")
            .field("ic", &self.ic())
            .finish()
    }
}
#[doc = "No Description\n\nYou can [`read`](crate::Reg::read) this register and get [`cc0_icvalue::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Cc0IcvalueSpec;
impl crate::RegisterSpec for Cc0IcvalueSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cc0_icvalue::R`](R) reader structure"]
impl crate::Readable for Cc0IcvalueSpec {}
#[doc = "`reset()` method sets CC0_ICVALUE to value 0"]
impl crate::Resettable for Cc0IcvalueSpec {}
