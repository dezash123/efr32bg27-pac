#[doc = "Register `CCLOAD32` reader"]
pub type R = crate::R<Ccload32Spec>;
#[doc = "Field `CCLOAD2` reader - CCLOAD Current Level 2"]
pub type Ccload2R = crate::FieldReader<u16>;
#[doc = "Field `CCLOAD3` reader - CCLOAD Current Level 3"]
pub type Ccload3R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - CCLOAD Current Level 2"]
    #[inline(always)]
    pub fn ccload2(&self) -> Ccload2R {
        Ccload2R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - CCLOAD Current Level 3"]
    #[inline(always)]
    pub fn ccload3(&self) -> Ccload3R {
        Ccload3R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCLOAD32")
            .field("ccload2", &self.ccload2())
            .field("ccload3", &self.ccload3())
            .finish()
    }
}
#[doc = "CCLOAD Current level 3 and 2\n\nYou can [`read`](crate::Reg::read) this register and get [`ccload32::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ccload32Spec;
impl crate::RegisterSpec for Ccload32Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccload32::R`](R) reader structure"]
impl crate::Readable for Ccload32Spec {}
#[doc = "`reset()` method sets CCLOAD32 to value 0"]
impl crate::Resettable for Ccload32Spec {}
