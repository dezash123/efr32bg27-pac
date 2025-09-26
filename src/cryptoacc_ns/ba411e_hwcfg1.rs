#[doc = "Register `BA411E_HWCFG1` reader"]
pub type R = crate::R<Ba411eHwcfg1Spec>;
#[doc = "Field `G_AESMODESPOSS` reader - G_AESMODESPOSS"]
pub type GAesmodespossR = crate::FieldReader<u16>;
#[doc = "Field `G_CS` reader - G_CS"]
pub type GCsR = crate::BitReader;
#[doc = "Field `G_USEMASKING` reader - G_USEMASKING"]
pub type GUsemaskingR = crate::BitReader;
#[doc = "Field `G_KEYSIZE` reader - G_KEYSIZE"]
pub type GKeysizeR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:8 - G_AESMODESPOSS"]
    #[inline(always)]
    pub fn g_aesmodesposs(&self) -> GAesmodespossR {
        GAesmodespossR::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 16 - G_CS"]
    #[inline(always)]
    pub fn g_cs(&self) -> GCsR {
        GCsR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - G_USEMASKING"]
    #[inline(always)]
    pub fn g_usemasking(&self) -> GUsemaskingR {
        GUsemaskingR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bits 24:26 - G_KEYSIZE"]
    #[inline(always)]
    pub fn g_keysize(&self) -> GKeysizeR {
        GKeysizeR::new(((self.bits >> 24) & 7) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BA411E_HWCFG1")
            .field("g_aesmodesposs", &self.g_aesmodesposs())
            .field("g_cs", &self.g_cs())
            .field("g_usemasking", &self.g_usemasking())
            .field("g_keysize", &self.g_keysize())
            .finish()
    }
}
#[doc = "\n\nYou can [`read`](crate::Reg::read) this register and get [`ba411e_hwcfg1::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ba411eHwcfg1Spec;
impl crate::RegisterSpec for Ba411eHwcfg1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ba411e_hwcfg1::R`](R) reader structure"]
impl crate::Readable for Ba411eHwcfg1Spec {}
#[doc = "`reset()` method sets BA411E_HWCFG1 to value 0x0703_017f"]
impl crate::Resettable for Ba411eHwcfg1Spec {
    const RESET_VALUE: u32 = 0x0703_017f;
}
