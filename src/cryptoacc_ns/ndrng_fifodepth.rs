#[doc = "Register `NDRNG_FIFODEPTH` reader"]
pub type R = crate::R<NdrngFifodepthSpec>;
#[doc = "Field `FIFODEPTH` reader - FIFODEPTH"]
pub type FifodepthR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - FIFODEPTH"]
    #[inline(always)]
    pub fn fifodepth(&self) -> FifodepthR {
        FifodepthR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_FIFODEPTH")
            .field("fifodepth", &self.fifodepth())
            .finish()
    }
}
#[doc = "FIFO depth register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifodepth::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngFifodepthSpec;
impl crate::RegisterSpec for NdrngFifodepthSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_fifodepth::R`](R) reader structure"]
impl crate::Readable for NdrngFifodepthSpec {}
#[doc = "`reset()` method sets NDRNG_FIFODEPTH to value 0"]
impl crate::Resettable for NdrngFifodepthSpec {}
