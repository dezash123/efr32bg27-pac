#[doc = "Register `BA411E_HWCFG2` reader"]
pub type R = crate::R<Ba411eHwcfg2Spec>;
#[doc = "Field `G_CTRSIZE` reader - G_CTRSIZE"]
pub type GCtrsizeR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - G_CTRSIZE"]
    #[inline(always)]
    pub fn g_ctrsize(&self) -> GCtrsizeR {
        GCtrsizeR::new((self.bits & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BA411E_HWCFG2")
            .field("g_ctrsize", &self.g_ctrsize())
            .finish()
    }
}
#[doc = "\n\nYou can [`read`](crate::Reg::read) this register and get [`ba411e_hwcfg2::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ba411eHwcfg2Spec;
impl crate::RegisterSpec for Ba411eHwcfg2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ba411e_hwcfg2::R`](R) reader structure"]
impl crate::Readable for Ba411eHwcfg2Spec {}
#[doc = "`reset()` method sets BA411E_HWCFG2 to value 0x80"]
impl crate::Resettable for Ba411eHwcfg2Spec {
    const RESET_VALUE: u32 = 0x80;
}
