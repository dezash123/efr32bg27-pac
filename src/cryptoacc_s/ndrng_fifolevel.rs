#[doc = "Register `NDRNG_FIFOLEVEL` reader"]
pub type R = crate::R<NdrngFifolevelSpec>;
#[doc = "Register `NDRNG_FIFOLEVEL` writer"]
pub type W = crate::W<NdrngFifolevelSpec>;
#[doc = "Field `FIFOLEVEL` reader - FIFOLEVEL"]
pub type FifolevelR = crate::FieldReader<u32>;
#[doc = "Field `FIFOLEVEL` writer - FIFOLEVEL"]
pub type FifolevelW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - FIFOLEVEL"]
    #[inline(always)]
    pub fn fifolevel(&self) -> FifolevelR {
        FifolevelR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_FIFOLEVEL")
            .field("fifolevel", &self.fifolevel())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - FIFOLEVEL"]
    #[inline(always)]
    pub fn fifolevel(&mut self) -> FifolevelW<'_, NdrngFifolevelSpec> {
        FifolevelW::new(self, 0)
    }
}
#[doc = "FIFO level register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifolevel::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_fifolevel::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngFifolevelSpec;
impl crate::RegisterSpec for NdrngFifolevelSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_fifolevel::R`](R) reader structure"]
impl crate::Readable for NdrngFifolevelSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_fifolevel::W`](W) writer structure"]
impl crate::Writable for NdrngFifolevelSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_FIFOLEVEL to value 0"]
impl crate::Resettable for NdrngFifolevelSpec {}
