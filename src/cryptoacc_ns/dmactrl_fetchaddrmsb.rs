#[doc = "Register `DMACTRL_FETCHADDRMSB` reader"]
pub type R = crate::R<DmactrlFetchaddrmsbSpec>;
#[doc = "Register `DMACTRL_FETCHADDRMSB` writer"]
pub type W = crate::W<DmactrlFetchaddrmsbSpec>;
#[doc = "Field `FETCH_ADDR_MSB` reader - FETCH_ADDR_MSB"]
pub type FetchAddrMsbR = crate::FieldReader<u32>;
#[doc = "Field `FETCH_ADDR_MSB` writer - FETCH_ADDR_MSB"]
pub type FetchAddrMsbW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - FETCH_ADDR_MSB"]
    #[inline(always)]
    pub fn fetch_addr_msb(&self) -> FetchAddrMsbR {
        FetchAddrMsbR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_FETCHADDRMSB")
            .field("fetch_addr_msb", &self.fetch_addr_msb())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - FETCH_ADDR_MSB"]
    #[inline(always)]
    pub fn fetch_addr_msb(&mut self) -> FetchAddrMsbW<'_, DmactrlFetchaddrmsbSpec> {
        FetchAddrMsbW::new(self, 0)
    }
}
#[doc = "Fetcher address (high).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchaddrmsb::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchaddrmsb::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlFetchaddrmsbSpec;
impl crate::RegisterSpec for DmactrlFetchaddrmsbSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_fetchaddrmsb::R`](R) reader structure"]
impl crate::Readable for DmactrlFetchaddrmsbSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_fetchaddrmsb::W`](W) writer structure"]
impl crate::Writable for DmactrlFetchaddrmsbSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_FETCHADDRMSB to value 0"]
impl crate::Resettable for DmactrlFetchaddrmsbSpec {}
