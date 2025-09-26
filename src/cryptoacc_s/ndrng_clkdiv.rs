#[doc = "Register `NDRNG_CLKDIV` reader"]
pub type R = crate::R<NdrngClkdivSpec>;
#[doc = "Register `NDRNG_CLKDIV` writer"]
pub type W = crate::W<NdrngClkdivSpec>;
#[doc = "Field `CLKDIV` reader - CLKDIV"]
pub type ClkdivR = crate::FieldReader;
#[doc = "Field `CLKDIV` writer - CLKDIV"]
pub type ClkdivW<'a, REG> = crate::FieldWriter<'a, REG, 8>;
impl R {
    #[doc = "Bits 0:7 - CLKDIV"]
    #[inline(always)]
    pub fn clkdiv(&self) -> ClkdivR {
        ClkdivR::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_CLKDIV")
            .field("clkdiv", &self.clkdiv())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:7 - CLKDIV"]
    #[inline(always)]
    pub fn clkdiv(&mut self) -> ClkdivW<'_, NdrngClkdivSpec> {
        ClkdivW::new(self, 0)
    }
}
#[doc = "Sample clock divider.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_clkdiv::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_clkdiv::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngClkdivSpec;
impl crate::RegisterSpec for NdrngClkdivSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_clkdiv::R`](R) reader structure"]
impl crate::Readable for NdrngClkdivSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_clkdiv::W`](W) writer structure"]
impl crate::Writable for NdrngClkdivSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_CLKDIV to value 0"]
impl crate::Resettable for NdrngClkdivSpec {}
