#[doc = "Register `DMACTRL_PUSHADDR_MSB` reader"]
pub type R = crate::R<DmactrlPushaddrMsbSpec>;
#[doc = "Register `DMACTRL_PUSHADDR_MSB` writer"]
pub type W = crate::W<DmactrlPushaddrMsbSpec>;
#[doc = "Field `PUSH_ADDR_MSB` reader - PUSH_ADDR_MSB"]
pub type PushAddrMsbR = crate::FieldReader<u32>;
#[doc = "Field `PUSH_ADDR_MSB` writer - PUSH_ADDR_MSB"]
pub type PushAddrMsbW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - PUSH_ADDR_MSB"]
    #[inline(always)]
    pub fn push_addr_msb(&self) -> PushAddrMsbR {
        PushAddrMsbR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_PUSHADDR_MSB")
            .field("push_addr_msb", &self.push_addr_msb())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - PUSH_ADDR_MSB"]
    #[inline(always)]
    pub fn push_addr_msb(&mut self) -> PushAddrMsbW<'_, DmactrlPushaddrMsbSpec> {
        PushAddrMsbW::new(self, 0)
    }
}
#[doc = "Pusher address (high).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_pushaddr_msb::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_pushaddr_msb::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlPushaddrMsbSpec;
impl crate::RegisterSpec for DmactrlPushaddrMsbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_pushaddr_msb::R`](R) reader structure"]
impl crate::Readable for DmactrlPushaddrMsbSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_pushaddr_msb::W`](W) writer structure"]
impl crate::Writable for DmactrlPushaddrMsbSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_PUSHADDR_MSB to value 0"]
impl crate::Resettable for DmactrlPushaddrMsbSpec {}
