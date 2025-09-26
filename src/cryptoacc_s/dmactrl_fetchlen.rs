#[doc = "Register `DMACTRL_FETCHLEN` reader"]
pub type R = crate::R<DmactrlFetchlenSpec>;
#[doc = "Register `DMACTRL_FETCHLEN` writer"]
pub type W = crate::W<DmactrlFetchlenSpec>;
#[doc = "Field `FETCH_LEN` reader - FETCH_LEN"]
pub type FetchLenR = crate::FieldReader<u32>;
#[doc = "Field `FETCH_LEN` writer - FETCH_LEN"]
pub type FetchLenW<'a, REG> = crate::FieldWriter<'a, REG, 28, u32>;
#[doc = "Field `FETCH_CSTADDR` reader - FETCH_CSTADDR"]
pub type FetchCstaddrR = crate::BitReader;
#[doc = "Field `FETCH_CSTADDR` writer - FETCH_CSTADDR"]
pub type FetchCstaddrW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FETCH_REALIGN` reader - FETCH_REALIGN"]
pub type FetchRealignR = crate::BitReader;
#[doc = "Field `FETCH_REALIGN` writer - FETCH_REALIGN"]
pub type FetchRealignW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:27 - FETCH_LEN"]
    #[inline(always)]
    pub fn fetch_len(&self) -> FetchLenR {
        FetchLenR::new(self.bits & 0x0fff_ffff)
    }
    #[doc = "Bit 28 - FETCH_CSTADDR"]
    #[inline(always)]
    pub fn fetch_cstaddr(&self) -> FetchCstaddrR {
        FetchCstaddrR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - FETCH_REALIGN"]
    #[inline(always)]
    pub fn fetch_realign(&self) -> FetchRealignR {
        FetchRealignR::new(((self.bits >> 29) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_FETCHLEN")
            .field("fetch_len", &self.fetch_len())
            .field("fetch_cstaddr", &self.fetch_cstaddr())
            .field("fetch_realign", &self.fetch_realign())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:27 - FETCH_LEN"]
    #[inline(always)]
    pub fn fetch_len(&mut self) -> FetchLenW<'_, DmactrlFetchlenSpec> {
        FetchLenW::new(self, 0)
    }
    #[doc = "Bit 28 - FETCH_CSTADDR"]
    #[inline(always)]
    pub fn fetch_cstaddr(&mut self) -> FetchCstaddrW<'_, DmactrlFetchlenSpec> {
        FetchCstaddrW::new(self, 28)
    }
    #[doc = "Bit 29 - FETCH_REALIGN"]
    #[inline(always)]
    pub fn fetch_realign(&mut self) -> FetchRealignW<'_, DmactrlFetchlenSpec> {
        FetchRealignW::new(self, 29)
    }
}
#[doc = "Fetcher request parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchlen::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchlen::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlFetchlenSpec;
impl crate::RegisterSpec for DmactrlFetchlenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_fetchlen::R`](R) reader structure"]
impl crate::Readable for DmactrlFetchlenSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_fetchlen::W`](W) writer structure"]
impl crate::Writable for DmactrlFetchlenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_FETCHLEN to value 0"]
impl crate::Resettable for DmactrlFetchlenSpec {}
