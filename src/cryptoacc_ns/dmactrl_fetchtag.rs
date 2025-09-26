#[doc = "Register `DMACTRL_FETCHTAG` reader"]
pub type R = crate::R<DmactrlFetchtagSpec>;
#[doc = "Register `DMACTRL_FETCHTAG` writer"]
pub type W = crate::W<DmactrlFetchtagSpec>;
#[doc = "Field `FETCH_TAG` reader - FETCH_TAG"]
pub type FetchTagR = crate::FieldReader<u32>;
#[doc = "Field `FETCH_TAG` writer - FETCH_TAG"]
pub type FetchTagW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - FETCH_TAG"]
    #[inline(always)]
    pub fn fetch_tag(&self) -> FetchTagR {
        FetchTagR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_FETCHTAG")
            .field("fetch_tag", &self.fetch_tag())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - FETCH_TAG"]
    #[inline(always)]
    pub fn fetch_tag(&mut self) -> FetchTagW<'_, DmactrlFetchtagSpec> {
        FetchTagW::new(self, 0)
    }
}
#[doc = "Fetcher user-tag (direct mode only, not used in scatter-gather mode).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchtag::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchtag::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlFetchtagSpec;
impl crate::RegisterSpec for DmactrlFetchtagSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_fetchtag::R`](R) reader structure"]
impl crate::Readable for DmactrlFetchtagSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_fetchtag::W`](W) writer structure"]
impl crate::Writable for DmactrlFetchtagSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_FETCHTAG to value 0"]
impl crate::Resettable for DmactrlFetchtagSpec {}
