#[doc = "Register `NDRNG_KEY1` reader"]
pub type R = crate::R<NdrngKey1Spec>;
#[doc = "Register `NDRNG_KEY1` writer"]
pub type W = crate::W<NdrngKey1Spec>;
#[doc = "Field `KEY1` reader - KEY1"]
pub type Key1R = crate::FieldReader<u32>;
#[doc = "Field `KEY1` writer - KEY1"]
pub type Key1W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - KEY1"]
    #[inline(always)]
    pub fn key1(&self) -> Key1R {
        Key1R::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_KEY1")
            .field("key1", &self.key1())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - KEY1"]
    #[inline(always)]
    pub fn key1(&mut self) -> Key1W<'_, NdrngKey1Spec> {
        Key1W::new(self, 0)
    }
}
#[doc = "Key register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngKey1Spec;
impl crate::RegisterSpec for NdrngKey1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_key1::R`](R) reader structure"]
impl crate::Readable for NdrngKey1Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_key1::W`](W) writer structure"]
impl crate::Writable for NdrngKey1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_KEY1 to value 0"]
impl crate::Resettable for NdrngKey1Spec {}
