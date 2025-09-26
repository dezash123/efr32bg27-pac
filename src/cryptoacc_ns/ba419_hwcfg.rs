#[doc = "Register `BA419_HWCFG` reader"]
pub type R = crate::R<Ba419HwcfgSpec>;
#[doc = "Field `G_SM4MODESPOSS` reader - G_SM4MODESPOSS"]
pub type GSm4modespossR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:6 - G_SM4MODESPOSS"]
    #[inline(always)]
    pub fn g_sm4modesposs(&self) -> GSm4modespossR {
        GSm4modespossR::new((self.bits & 0x7f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BA419_HWCFG")
            .field("g_sm4modesposs", &self.g_sm4modesposs())
            .finish()
    }
}
#[doc = "\n\nYou can [`read`](crate::Reg::read) this register and get [`ba419_hwcfg::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ba419HwcfgSpec;
impl crate::RegisterSpec for Ba419HwcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ba419_hwcfg::R`](R) reader structure"]
impl crate::Readable for Ba419HwcfgSpec {}
#[doc = "`reset()` method sets BA419_HWCFG to value 0"]
impl crate::Resettable for Ba419HwcfgSpec {}
