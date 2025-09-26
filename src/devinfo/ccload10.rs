#[doc = "Register `CCLOAD10` reader"]
pub type R = crate::R<Ccload10Spec>;
#[doc = "Field `CCLOAD0` reader - CCLOAD Current Level 0"]
pub type Ccload0R = crate::FieldReader<u16>;
#[doc = "Field `CCLOAD1` reader - CCLOAD Current Level 1"]
pub type Ccload1R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - CCLOAD Current Level 0"]
    #[inline(always)]
    pub fn ccload0(&self) -> Ccload0R {
        Ccload0R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - CCLOAD Current Level 1"]
    #[inline(always)]
    pub fn ccload1(&self) -> Ccload1R {
        Ccload1R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCLOAD10")
            .field("ccload0", &self.ccload0())
            .field("ccload1", &self.ccload1())
            .finish()
    }
}
#[doc = "CCLOAD Current level 1 and 0\n\nYou can [`read`](crate::Reg::read) this register and get [`ccload10::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ccload10Spec;
impl crate::RegisterSpec for Ccload10Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccload10::R`](R) reader structure"]
impl crate::Readable for Ccload10Spec {}
#[doc = "`reset()` method sets CCLOAD10 to value 0"]
impl crate::Resettable for Ccload10Spec {}
