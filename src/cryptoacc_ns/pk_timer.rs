#[doc = "Register `PK_TIMER` reader"]
pub type R = crate::R<PkTimerSpec>;
#[doc = "Register `PK_TIMER` writer"]
pub type W = crate::W<PkTimerSpec>;
#[doc = "Field `TIMER` reader - TIMER"]
pub type TimerR = crate::FieldReader<u32>;
#[doc = "Field `TIMER` writer - TIMER"]
pub type TimerW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - TIMER"]
    #[inline(always)]
    pub fn timer(&self) -> TimerR {
        TimerR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PK_TIMER")
            .field("timer", &self.timer())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - TIMER"]
    #[inline(always)]
    pub fn timer(&mut self) -> TimerW<'_, PkTimerSpec> {
        TimerW::new(self, 0)
    }
}
#[doc = "Timer register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_timer::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_timer::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PkTimerSpec;
impl crate::RegisterSpec for PkTimerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pk_timer::R`](R) reader structure"]
impl crate::Readable for PkTimerSpec {}
#[doc = "`write(|w| ..)` method takes [`pk_timer::W`](W) writer structure"]
impl crate::Writable for PkTimerSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PK_TIMER to value 0"]
impl crate::Resettable for PkTimerSpec {}
