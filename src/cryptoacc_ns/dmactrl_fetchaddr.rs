#[doc = "Register `DMACTRL_FETCHADDR` reader"]
pub type R = crate::R<DmactrlFetchaddrSpec>;
#[doc = "Register `DMACTRL_FETCHADDR` writer"]
pub type W = crate::W<DmactrlFetchaddrSpec>;
#[doc = "Field `FETCH_ADDR_LSB` reader - FETCH_ADDR_LSB"]
pub type FetchAddrLsbR = crate::FieldReader<u32>;
#[doc = "Field `FETCH_ADDR_LSB` writer - FETCH_ADDR_LSB"]
pub type FetchAddrLsbW<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - FETCH_ADDR_LSB"]
    #[inline(always)]
    pub fn fetch_addr_lsb(&self) -> FetchAddrLsbR {
        FetchAddrLsbR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_FETCHADDR")
            .field("fetch_addr_lsb", &self.fetch_addr_lsb())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - FETCH_ADDR_LSB"]
    #[inline(always)]
    pub fn fetch_addr_lsb(&mut self) -> FetchAddrLsbW<'_, DmactrlFetchaddrSpec> {
        FetchAddrLsbW::new(self, 0)
    }
}
#[doc = "Fetcher address (low).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchaddr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchaddr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlFetchaddrSpec;
impl crate::RegisterSpec for DmactrlFetchaddrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_fetchaddr::R`](R) reader structure"]
impl crate::Readable for DmactrlFetchaddrSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_fetchaddr::W`](W) writer structure"]
impl crate::Writable for DmactrlFetchaddrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_FETCHADDR to value 0"]
impl crate::Resettable for DmactrlFetchaddrSpec {}
