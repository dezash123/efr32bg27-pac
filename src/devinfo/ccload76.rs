#[doc = "Register `CCLOAD76` reader"]
pub type R = crate::R<Ccload76Spec>;
#[doc = "Field `CCLOAD6` reader - CCLOAD Current Level 6"]
pub type Ccload6R = crate::FieldReader<u16>;
#[doc = "Field `CCLOAD7` reader - CCLOAD Current Level 7"]
pub type Ccload7R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - CCLOAD Current Level 6"]
    #[inline(always)]
    pub fn ccload6(&self) -> Ccload6R {
        Ccload6R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - CCLOAD Current Level 7"]
    #[inline(always)]
    pub fn ccload7(&self) -> Ccload7R {
        Ccload7R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCLOAD76")
            .field("ccload6", &self.ccload6())
            .field("ccload7", &self.ccload7())
            .finish()
    }
}
#[doc = "CCLOAD Current level 7 and 6\n\nYou can [`read`](crate::Reg::read) this register and get [`ccload76::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ccload76Spec;
impl crate::RegisterSpec for Ccload76Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccload76::R`](R) reader structure"]
impl crate::Readable for Ccload76Spec {}
#[doc = "`reset()` method sets CCLOAD76 to value 0"]
impl crate::Resettable for Ccload76Spec {}
