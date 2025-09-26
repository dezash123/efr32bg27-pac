#[doc = "Register `NDRNG_KEY2` reader"]
pub type R = crate::R<NdrngKey2Spec>;
#[doc = "Register `NDRNG_KEY2` writer"]
pub type W = crate::W<NdrngKey2Spec>;
#[doc = "Field `KEY2` reader - KEY2"]
pub type Key2R = crate::FieldReader<u32>;
#[doc = "Field `KEY2` writer - KEY2"]
pub type Key2W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - KEY2"]
    #[inline(always)]
    pub fn key2(&self) -> Key2R {
        Key2R::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_KEY2")
            .field("key2", &self.key2())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - KEY2"]
    #[inline(always)]
    pub fn key2(&mut self) -> Key2W<'_, NdrngKey2Spec> {
        Key2W::new(self, 0)
    }
}
#[doc = "Key register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngKey2Spec;
impl crate::RegisterSpec for NdrngKey2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_key2::R`](R) reader structure"]
impl crate::Readable for NdrngKey2Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_key2::W`](W) writer structure"]
impl crate::Writable for NdrngKey2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_KEY2 to value 0"]
impl crate::Resettable for NdrngKey2Spec {}
