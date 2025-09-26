#[doc = "Register `DMACTRL_IFMASKED` reader"]
pub type R = crate::R<DmactrlIfmaskedSpec>;
#[doc = "Field `INT_STAT` reader - INT_STAT"]
pub type IntStatR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - INT_STAT"]
    #[inline(always)]
    pub fn int_stat(&self) -> IntStatR {
        IntStatR::new((self.bits & 0x3f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_IFMASKED")
            .field("int_stat", &self.int_stat())
            .finish()
    }
}
#[doc = "Interrupt status.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_ifmasked::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlIfmaskedSpec;
impl crate::RegisterSpec for DmactrlIfmaskedSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_ifmasked::R`](R) reader structure"]
impl crate::Readable for DmactrlIfmaskedSpec {}
#[doc = "`reset()` method sets DMACTRL_IFMASKED to value 0"]
impl crate::Resettable for DmactrlIfmaskedSpec {}
