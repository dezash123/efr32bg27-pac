#[doc = "Register `DMACTRL_PUSHLEN` reader"]
pub type R = crate::R<DmactrlPushlenSpec>;
#[doc = "Register `DMACTRL_PUSHLEN` writer"]
pub type W = crate::W<DmactrlPushlenSpec>;
#[doc = "Field `PUSH_LEN` reader - PUSH_LEN"]
pub type PushLenR = crate::FieldReader<u32>;
#[doc = "Field `PUSH_LEN` writer - PUSH_LEN"]
pub type PushLenW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
#[doc = "Field `PUSH_CSTADDR` reader - PUSH_CSTADDR"]
pub type PushCstaddrR = crate::BitReader;
#[doc = "Field `PUSH_CSTADDR` writer - PUSH_CSTADDR"]
pub type PushCstaddrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PUSH_REALIGN` reader - PUSH_REALIGN"]
pub type PushRealignR = crate::BitReader;
#[doc = "Field `PUSH_REALIGN` writer - PUSH_REALIGN"]
pub type PushRealignW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PUSH_DISCARD` reader - PUSH_DISCARD"]
pub type PushDiscardR = crate::BitReader;
#[doc = "Field `PUSH_DISCARD` writer - PUSH_DISCARD"]
pub type PushDiscardW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:27 - PUSH_LEN"]
    #[inline(always)]
    pub fn push_len(&self) -> PushLenR {
        PushLenR::new(self.bits & 0x0fff_ffff)
    }
    #[doc = "Bit 28 - PUSH_CSTADDR"]
    #[inline(always)]
    pub fn push_cstaddr(&self) -> PushCstaddrR {
        PushCstaddrR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - PUSH_REALIGN"]
    #[inline(always)]
    pub fn push_realign(&self) -> PushRealignR {
        PushRealignR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - PUSH_DISCARD"]
    #[inline(always)]
    pub fn push_discard(&self) -> PushDiscardR {
        PushDiscardR::new(((self.bits >> 30) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_PUSHLEN")
            .field("push_len", &self.push_len())
            .field("push_cstaddr", &self.push_cstaddr())
            .field("push_realign", &self.push_realign())
            .field("push_discard", &self.push_discard())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:27 - PUSH_LEN"]
    #[inline(always)]
    pub fn push_len(&mut self) -> PushLenW<'_, DmactrlPushlenSpec> {
        PushLenW::new(self, 0)
    }
    #[doc = "Bit 28 - PUSH_CSTADDR"]
    #[inline(always)]
    pub fn push_cstaddr(&mut self) -> PushCstaddrW<'_, DmactrlPushlenSpec> {
        PushCstaddrW::new(self, 28)
    }
    #[doc = "Bit 29 - PUSH_REALIGN"]
    #[inline(always)]
    pub fn push_realign(&mut self) -> PushRealignW<'_, DmactrlPushlenSpec> {
        PushRealignW::new(self, 29)
    }
    #[doc = "Bit 30 - PUSH_DISCARD"]
    #[inline(always)]
    pub fn push_discard(&mut self) -> PushDiscardW<'_, DmactrlPushlenSpec> {
        PushDiscardW::new(self, 30)
    }
}
#[doc = "Pusher request parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_pushlen::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_pushlen::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlPushlenSpec;
impl crate::RegisterSpec for DmactrlPushlenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_pushlen::R`](R) reader structure"]
impl crate::Readable for DmactrlPushlenSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_pushlen::W`](W) writer structure"]
impl crate::Writable for DmactrlPushlenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_PUSHLEN to value 0"]
impl crate::Resettable for DmactrlPushlenSpec {}
