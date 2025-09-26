#[doc = "Register `NDRNG_AIS31CONF2` reader"]
pub type R = crate::R<NdrngAis31conf2Spec>;
#[doc = "Register `NDRNG_AIS31CONF2` writer"]
pub type W = crate::W<NdrngAis31conf2Spec>;
#[doc = "Field `HMIN` reader - HMIN"]
pub type HminR = crate::FieldReader<u16>;
#[doc = "Field `HMIN` writer - HMIN"]
pub type HminW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
#[doc = "Field `HMAX` reader - HMAX"]
pub type HmaxR = crate::FieldReader<u16>;
#[doc = "Field `HMAX` writer - HMAX"]
pub type HmaxW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
impl R {
    #[doc = "Bits 0:14 - HMIN"]
    #[inline(always)]
    pub fn hmin(&self) -> HminR {
        HminR::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 16:30 - HMAX"]
    #[inline(always)]
    pub fn hmax(&self) -> HmaxR {
        HmaxR::new(((self.bits >> 16) & 0x7fff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_AIS31CONF2")
            .field("hmin", &self.hmin())
            .field("hmax", &self.hmax())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:14 - HMIN"]
    #[inline(always)]
    pub fn hmin(&mut self) -> HminW<'_, NdrngAis31conf2Spec> {
        HminW::new(self, 0)
    }
    #[doc = "Bits 16:30 - HMAX"]
    #[inline(always)]
    pub fn hmax(&mut self) -> HmaxW<'_, NdrngAis31conf2Spec> {
        HmaxW::new(self, 16)
    }
}
#[doc = "AIS31 configuration register 2.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31conf2::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31conf2::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngAis31conf2Spec;
impl crate::RegisterSpec for NdrngAis31conf2Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_ais31conf2::R`](R) reader structure"]
impl crate::Readable for NdrngAis31conf2Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_ais31conf2::W`](W) writer structure"]
impl crate::Writable for NdrngAis31conf2Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_AIS31CONF2 to value 0"]
impl crate::Resettable for NdrngAis31conf2Spec {}
