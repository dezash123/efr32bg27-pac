#[doc = "Register `NDRNG_TESTDATA` writer"]
pub type W = crate::W<NdrngTestdataSpec>;
#[doc = "Field `TESTDATA` writer - TESTDATA"]
pub type TestdataW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<NdrngTestdataSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bits 0:31 - TESTDATA"]
    #[inline(always)]
    pub fn testdata(&mut self) -> TestdataW<'_, NdrngTestdataSpec> {
        TestdataW::new(self, 0)
    }
}
#[doc = "Test data register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_testdata::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngTestdataSpec;
impl crate::RegisterSpec for NdrngTestdataSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`ndrng_testdata::W`](W) writer structure"]
impl crate::Writable for NdrngTestdataSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_TESTDATA to value 0"]
impl crate::Resettable for NdrngTestdataSpec {}
