#[doc = "Register `CCLOAD54` reader"]
pub type R = crate::R<Ccload54Spec>;
#[doc = "Field `CCLOAD4` reader - CCLOAD Current Level 4"]
pub type Ccload4R = crate::FieldReader<u16>;
#[doc = "Field `CCLOAD5` reader - CCLOAD Current Level 5"]
pub type Ccload5R = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - CCLOAD Current Level 4"]
    #[inline(always)]
    pub fn ccload4(&self) -> Ccload4R {
        Ccload4R::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - CCLOAD Current Level 5"]
    #[inline(always)]
    pub fn ccload5(&self) -> Ccload5R {
        Ccload5R::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCLOAD54")
            .field("ccload4", &self.ccload4())
            .field("ccload5", &self.ccload5())
            .finish()
    }
}
#[doc = "CCLOAD Current level 5 and 4\n\nYou can [`read`](crate::Reg::read) this register and get [`ccload54::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ccload54Spec;
impl crate::RegisterSpec for Ccload54Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccload54::R`](R) reader structure"]
impl crate::Readable for Ccload54Spec {}
#[doc = "`reset()` method sets CCLOAD54 to value 0"]
impl crate::Resettable for Ccload54Spec {}
