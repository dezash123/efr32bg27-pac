#[doc = "Register `QK_VER` reader"]
pub type R = crate::R<QkVerSpec>;
#[doc = "Field `QK_VERSION` reader - QK_VERSION"]
pub type QkVersionR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - QK_VERSION"]
    #[inline(always)]
    pub fn qk_version(&self) -> QkVersionR {
        QkVersionR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("QK_VER")
            .field("qk_version", &self.qk_version())
            .finish()
    }
}
#[doc = "Quiddikey Version register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_ver::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QkVerSpec;
impl crate::RegisterSpec for QkVerSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qk_ver::R`](R) reader structure"]
impl crate::Readable for QkVerSpec {}
#[doc = "`reset()` method sets QK_VER to value 0x1891_0201"]
impl crate::Resettable for QkVerSpec {
    const RESET_VALUE: u32 = 0x1891_0201;
}
