#[doc = "Register `NDRNG_SWOFFTMRVAL` reader"]
pub type R = crate::R<NdrngSwofftmrvalSpec>;
#[doc = "Register `NDRNG_SWOFFTMRVAL` writer"]
pub type W = crate::W<NdrngSwofftmrvalSpec>;
#[doc = "Field `SWOFFTMRVAL` reader - SWOFFTMRVAL"]
pub type SwofftmrvalR = crate::FieldReader<u16>;
#[doc = "Field `SWOFFTMRVAL` writer - SWOFFTMRVAL"]
pub type SwofftmrvalW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - SWOFFTMRVAL"]
    #[inline(always)]
    pub fn swofftmrval(&self) -> SwofftmrvalR {
        SwofftmrvalR::new((self.bits & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_SWOFFTMRVAL")
            .field("swofftmrval", &self.swofftmrval())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - SWOFFTMRVAL"]
    #[inline(always)]
    pub fn swofftmrval(&mut self) -> SwofftmrvalW<'_, NdrngSwofftmrvalSpec> {
        SwofftmrvalW::new(self, 0)
    }
}
#[doc = "Switch off timer value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_swofftmrval::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_swofftmrval::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngSwofftmrvalSpec;
impl crate::RegisterSpec for NdrngSwofftmrvalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_swofftmrval::R`](R) reader structure"]
impl crate::Readable for NdrngSwofftmrvalSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_swofftmrval::W`](W) writer structure"]
impl crate::Writable for NdrngSwofftmrvalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_SWOFFTMRVAL to value 0xffff"]
impl crate::Resettable for NdrngSwofftmrvalSpec {
    const RESET_VALUE: u32 = 0xffff;
}
