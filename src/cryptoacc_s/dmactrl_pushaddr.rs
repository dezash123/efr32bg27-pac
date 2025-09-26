#[doc = "Register `DMACTRL_PUSHADDR` reader"]
pub type R = crate::R<DmactrlPushaddrSpec>;
#[doc = "Register `DMACTRL_PUSHADDR` writer"]
pub type W = crate::W<DmactrlPushaddrSpec>;
#[doc = "Field `PUSH_ADDR_LSB` reader - PUSH_ADDR_LSB"]
pub type PushAddrLsbR = crate::FieldReader<u32>;
#[doc = "Field `PUSH_ADDR_LSB` writer - PUSH_ADDR_LSB"]
pub type PushAddrLsbW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - PUSH_ADDR_LSB"]
    #[inline(always)]
    pub fn push_addr_lsb(&self) -> PushAddrLsbR {
        PushAddrLsbR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_PUSHADDR")
            .field("push_addr_lsb", &self.push_addr_lsb())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - PUSH_ADDR_LSB"]
    #[inline(always)]
    pub fn push_addr_lsb(&mut self) -> PushAddrLsbW<'_, DmactrlPushaddrSpec> {
        PushAddrLsbW::new(self, 0)
    }
}
#[doc = "Pusher address (low).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_pushaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_pushaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlPushaddrSpec;
impl crate::RegisterSpec for DmactrlPushaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_pushaddr::R`](R) reader structure"]
impl crate::Readable for DmactrlPushaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_pushaddr::W`](W) writer structure"]
impl crate::Writable for DmactrlPushaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_PUSHADDR to value 0"]
impl crate::Resettable for DmactrlPushaddrSpec {}
