#[doc = "Register `BA413_HWCFG` reader"]
pub type R = crate::R<Ba413HwcfgSpec>;
#[doc = "Field `G_HASHMASKFUNC` reader - G_HASHMASKFUNC"]
pub type GHashmaskfuncR = crate::FieldReader;
#[doc = "Field `G_HASHPADDING` reader - G_HASHPADDING"]
pub type GHashpaddingR = crate::BitReader;
#[doc = "Field `G_HMAC_ENABLED` reader - G_HMAC_ENABLED"]
pub type GHmacEnabledR = crate::BitReader;
#[doc = "Field `G_HASHVERIFYDIGEST` reader - G_HASHVERIFYDIGEST"]
pub type GHashverifydigestR = crate::BitReader;
impl R {
    #[doc = "Bits 0:6 - G_HASHMASKFUNC"]
    #[inline(always)]
    pub fn g_hashmaskfunc(&self) -> GHashmaskfuncR {
        GHashmaskfuncR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 16 - G_HASHPADDING"]
    #[inline(always)]
    pub fn g_hashpadding(&self) -> GHashpaddingR {
        GHashpaddingR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - G_HMAC_ENABLED"]
    #[inline(always)]
    pub fn g_hmac_enabled(&self) -> GHmacEnabledR {
        GHmacEnabledR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - G_HASHVERIFYDIGEST"]
    #[inline(always)]
    pub fn g_hashverifydigest(&self) -> GHashverifydigestR {
        GHashverifydigestR::new(((self.bits >> 18) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BA413_HWCFG")
            .field("g_hashmaskfunc", &self.g_hashmaskfunc())
            .field("g_hashpadding", &self.g_hashpadding())
            .field("g_hmac_enabled", &self.g_hmac_enabled())
            .field("g_hashverifydigest", &self.g_hashverifydigest())
            .finish()
    }
}
#[doc = "\n\nYou can [`read`](crate::Reg::read) this register and get [`ba413_hwcfg::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ba413HwcfgSpec;
impl crate::RegisterSpec for Ba413HwcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ba413_hwcfg::R`](R) reader structure"]
impl crate::Readable for Ba413HwcfgSpec {}
#[doc = "`reset()` method sets BA413_HWCFG to value 0x0003_007f"]
impl crate::Resettable for Ba413HwcfgSpec {
    const RESET_VALUE: u32 = 0x0003_007f;
}
