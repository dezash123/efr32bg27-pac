#[doc = "Register `NDRNG_KEY3` reader"]
pub type R = crate::R<NdrngKey3Spec>;
#[doc = "Register `NDRNG_KEY3` writer"]
pub type W = crate::W<NdrngKey3Spec>;
#[doc = "Field `KEY3` reader - KEY3"]
pub type Key3R = crate::FieldReader<u32>;
#[doc = "Field `KEY3` writer - KEY3"]
pub type Key3W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - KEY3"]
    #[inline(always)]
    pub fn key3(&self) -> Key3R {
        Key3R::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_KEY3")
            .field("key3", &self.key3())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - KEY3"]
    #[inline(always)]
    pub fn key3(&mut self) -> Key3W<'_, NdrngKey3Spec> {
        Key3W::new(self, 0)
    }
}
#[doc = "Key register (LSB).\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key3::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key3::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngKey3Spec;
impl crate::RegisterSpec for NdrngKey3Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_key3::R`](R) reader structure"]
impl crate::Readable for NdrngKey3Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_key3::W`](W) writer structure"]
impl crate::Writable for NdrngKey3Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_KEY3 to value 0"]
impl crate::Resettable for NdrngKey3Spec {}
