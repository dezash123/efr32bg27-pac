#[doc = "Register `PPUNSFS` reader"]
pub type R = crate::R<PpunsfsSpec>;
#[doc = "Field `PPUFSPERIPHID` reader - Peripheral ID"]
pub type PpufsperiphidR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Peripheral ID"]
    #[inline(always)]
    pub fn ppufsperiphid(&self) -> PpufsperiphidR {
        PpufsperiphidR::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PPUNSFS")
            .field("ppufsperiphid", &self.ppufsperiphid())
            .finish()
    }
}
#[doc = "Read this register to query the fault status.\n\nYou can [`read`](crate::Reg::read) this register and get [`ppunsfs::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PpunsfsSpec;
impl crate::RegisterSpec for PpunsfsSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ppunsfs::R`](R) reader structure"]
impl crate::Readable for PpunsfsSpec {}
#[doc = "`reset()` method sets PPUNSFS to value 0"]
impl crate::Resettable for PpunsfsSpec {}
