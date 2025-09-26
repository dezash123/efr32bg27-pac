#[doc = "Register `DMACTRL_START` writer"]
pub type W = crate::W<DmactrlStartSpec>;
#[doc = "Field `START_FETCH` writer - START_FETCH"]
pub type StartFetchW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `START_PUSH` writer - START_PUSH"]
pub type StartPushW<'a, REG> = crate::BitWriter<'a, REG>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<DmactrlStartSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bit 0 - START_FETCH"]
    #[inline(always)]
    pub fn start_fetch(&mut self) -> StartFetchW<'_, DmactrlStartSpec> {
        StartFetchW::new(self, 0)
    }
    #[doc = "Bit 1 - START_PUSH"]
    #[inline(always)]
    pub fn start_push(&mut self) -> StartPushW<'_, DmactrlStartSpec> {
        StartPushW::new(self, 1)
    }
}
#[doc = "Start register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_start::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlStartSpec;
impl crate::RegisterSpec for DmactrlStartSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dmactrl_start::W`](W) writer structure"]
impl crate::Writable for DmactrlStartSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_START to value 0"]
impl crate::Resettable for DmactrlStartSpec {}
