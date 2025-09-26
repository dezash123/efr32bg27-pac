#[doc = "Register `NDRNG_REPTHRES` reader"]
pub type R = crate::R<NdrngRepthresSpec>;
#[doc = "Register `NDRNG_REPTHRES` writer"]
pub type W = crate::W<NdrngRepthresSpec>;
#[doc = "Field `REPEATTHRESHOLD` reader - REPEATTHRESHOLD"]
pub type RepeatthresholdR = crate::FieldReader;
#[doc = "Field `REPEATTHRESHOLD` writer - REPEATTHRESHOLD"]
pub type RepeatthresholdW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5 - REPEATTHRESHOLD"]
    #[inline(always)]
    pub fn repeatthreshold(&self) -> RepeatthresholdR {
        RepeatthresholdR::new((self.bits & 0x3f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_REPTHRES")
            .field("repeatthreshold", &self.repeatthreshold())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:5 - REPEATTHRESHOLD"]
    #[inline(always)]
    pub fn repeatthreshold(&mut self) -> RepeatthresholdW<'_, NdrngRepthresSpec> {
        RepeatthresholdW::new(self, 0)
    }
}
#[doc = "Repetition Test Count Cut-Off value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_repthres::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_repthres::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngRepthresSpec;
impl crate::RegisterSpec for NdrngRepthresSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_repthres::R`](R) reader structure"]
impl crate::Readable for NdrngRepthresSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_repthres::W`](W) writer structure"]
impl crate::Writable for NdrngRepthresSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_REPTHRES to value 0x29"]
impl crate::Resettable for NdrngRepthresSpec {
    const RESET_VALUE: u32 = 0x29;
}
