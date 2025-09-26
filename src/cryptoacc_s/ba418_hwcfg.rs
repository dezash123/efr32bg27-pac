#[doc = "Register `BA418_HWCFG` reader"]
pub type R = crate::R<Ba418HwcfgSpec>;
#[doc = "Field `G_SHA3CTXTEN` reader - G_SHA3CTXTEN"]
pub type GSha3ctxtenR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - G_SHA3CTXTEN"]
    #[inline(always)]
    pub fn g_sha3ctxten(&self) -> GSha3ctxtenR {
        GSha3ctxtenR::new((self.bits & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BA418_HWCFG")
            .field("g_sha3ctxten", &self.g_sha3ctxten())
            .finish()
    }
}
#[doc = "\n\nYou can [`read`](crate::Reg::read) this register and get [`ba418_hwcfg::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ba418HwcfgSpec;
impl crate::RegisterSpec for Ba418HwcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ba418_hwcfg::R`](R) reader structure"]
impl crate::Readable for Ba418HwcfgSpec {}
#[doc = "`reset()` method sets BA418_HWCFG to value 0x01"]
impl crate::Resettable for Ba418HwcfgSpec {
    const RESET_VALUE: u32 = 0x01;
}
