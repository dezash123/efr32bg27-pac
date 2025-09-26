#[doc = "Register `NDRNG_PROPTHRES` reader"]
pub type R = crate::R<NdrngPropthresSpec>;
#[doc = "Register `NDRNG_PROPTHRES` writer"]
pub type W = crate::W<NdrngPropthresSpec>;
#[doc = "Field `PROPTHRESHOLD` reader - PROPTHRESHOLD"]
pub type PropthresholdR = crate::FieldReader<u16>;
#[doc = "Field `PROPTHRESHOLD` writer - PROPTHRESHOLD"]
pub type PropthresholdW<'a, REG> = crate::FieldWriter<'a, REG, 10, u16>;
impl R {
    #[doc = "Bits 0:9 - PROPTHRESHOLD"]
    #[inline(always)]
    pub fn propthreshold(&self) -> PropthresholdR {
        PropthresholdR::new((self.bits & 0x03ff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_PROPTHRES")
            .field("propthreshold", &self.propthreshold())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:9 - PROPTHRESHOLD"]
    #[inline(always)]
    pub fn propthreshold(&mut self) -> PropthresholdW<'_, NdrngPropthresSpec> {
        PropthresholdW::new(self, 0)
    }
}
#[doc = "Adaptive Proportion Test (1024-sample window) Cut-Off value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_propthres::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_propthres::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngPropthresSpec;
impl crate::RegisterSpec for NdrngPropthresSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_propthres::R`](R) reader structure"]
impl crate::Readable for NdrngPropthresSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_propthres::W`](W) writer structure"]
impl crate::Writable for NdrngPropthresSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_PROPTHRES to value 0x0319"]
impl crate::Resettable for NdrngPropthresSpec {
    const RESET_VALUE: u32 = 0x0319;
}
