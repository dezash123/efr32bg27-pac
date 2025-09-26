#[doc = "Register `DMACTRL_IF` reader"]
pub type R = crate::R<DmactrlIfSpec>;
#[doc = "Field `INT_STATRAW` reader - INT_STATRAW"]
pub type IntStatrawR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:5 - INT_STATRAW"]
    #[inline(always)]
    pub fn int_statraw(&self) -> IntStatrawR {
        IntStatrawR::new((self.bits & 0x3f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_IF")
            .field("int_statraw", &self.int_statraw())
            .finish()
    }
}
#[doc = "Interrupt raw status.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_if::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlIfSpec;
impl crate::RegisterSpec for DmactrlIfSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_if::R`](R) reader structure"]
impl crate::Readable for DmactrlIfSpec {}
#[doc = "`reset()` method sets DMACTRL_IF to value 0"]
impl crate::Resettable for DmactrlIfSpec {}
