#[doc = "Register `NDRNG_FIFOTHRESH` reader"]
pub type R = crate::R<NdrngFifothreshSpec>;
#[doc = "Register `NDRNG_FIFOTHRESH` writer"]
pub type W = crate::W<NdrngFifothreshSpec>;
#[doc = "Field `FIFOTHRESHOLD` reader - FIFOTHRESHOLD"]
pub type FifothresholdR = crate::FieldReader<u32>;
#[doc = "Field `FIFOTHRESHOLD` writer - FIFOTHRESHOLD"]
pub type FifothresholdW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - FIFOTHRESHOLD"]
    #[inline(always)]
    pub fn fifothreshold(&self) -> FifothresholdR {
        FifothresholdR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_FIFOTHRESH")
            .field("fifothreshold", &self.fifothreshold())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - FIFOTHRESHOLD"]
    #[inline(always)]
    pub fn fifothreshold(&mut self) -> FifothresholdW<'_, NdrngFifothreshSpec> {
        FifothresholdW::new(self, 0)
    }
}
#[doc = "FIFO threshold register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifothresh::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_fifothresh::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngFifothreshSpec;
impl crate::RegisterSpec for NdrngFifothreshSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_fifothresh::R`](R) reader structure"]
impl crate::Readable for NdrngFifothreshSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_fifothresh::W`](W) writer structure"]
impl crate::Writable for NdrngFifothreshSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_FIFOTHRESH to value 0"]
impl crate::Resettable for NdrngFifothreshSpec {}
