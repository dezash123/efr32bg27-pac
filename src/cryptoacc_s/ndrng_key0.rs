#[doc = "Register `NDRNG_KEY0` reader"]
pub type R = crate::R<NdrngKey0Spec>;
#[doc = "Register `NDRNG_KEY0` writer"]
pub type W = crate::W<NdrngKey0Spec>;
#[doc = "Field `KEY0` reader - KEY0"]
pub type Key0R = crate::FieldReader<u32>;
#[doc = "Field `KEY0` writer - KEY0"]
pub type Key0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - KEY0"]
    #[inline(always)]
    pub fn key0(&self) -> Key0R {
        Key0R::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_KEY0")
            .field("key0", &self.key0())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - KEY0"]
    #[inline(always)]
    pub fn key0(&mut self) -> Key0W<'_, NdrngKey0Spec> {
        Key0W::new(self, 0)
    }
}
#[doc = "Key register (MSB).\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngKey0Spec;
impl crate::RegisterSpec for NdrngKey0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_key0::R`](R) reader structure"]
impl crate::Readable for NdrngKey0Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_key0::W`](W) writer structure"]
impl crate::Writable for NdrngKey0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_KEY0 to value 0"]
impl crate::Resettable for NdrngKey0Spec {}
