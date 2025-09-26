#[doc = "Register `NDRNG_AIS31CONF1` reader"]
pub type R = crate::R<NdrngAis31conf1Spec>;
#[doc = "Register `NDRNG_AIS31CONF1` writer"]
pub type W = crate::W<NdrngAis31conf1Spec>;
#[doc = "Field `ONLINEREPTHRESHOLD` reader - ONLINEREPTHRESHOLD"]
pub type OnlinerepthresholdR = crate::FieldReader<u16>;
#[doc = "Field `ONLINEREPTHRESHOLD` writer - ONLINEREPTHRESHOLD"]
pub type OnlinerepthresholdW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
#[doc = "Field `HEXPECTEDVALUE` reader - HEXPECTEDVALUE"]
pub type HexpectedvalueR = crate::FieldReader<u16>;
#[doc = "Field `HEXPECTEDVALUE` writer - HEXPECTEDVALUE"]
pub type HexpectedvalueW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
impl R {
    #[doc = "Bits 0:14 - ONLINEREPTHRESHOLD"]
    #[inline(always)]
    pub fn onlinerepthreshold(&self) -> OnlinerepthresholdR {
        OnlinerepthresholdR::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 16:30 - HEXPECTEDVALUE"]
    #[inline(always)]
    pub fn hexpectedvalue(&self) -> HexpectedvalueR {
        HexpectedvalueR::new(((self.bits >> 16) & 0x7fff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_AIS31CONF1")
            .field("onlinerepthreshold", &self.onlinerepthreshold())
            .field("hexpectedvalue", &self.hexpectedvalue())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:14 - ONLINEREPTHRESHOLD"]
    #[inline(always)]
    pub fn onlinerepthreshold(&mut self) -> OnlinerepthresholdW<'_, NdrngAis31conf1Spec> {
        OnlinerepthresholdW::new(self, 0)
    }
    #[doc = "Bits 16:30 - HEXPECTEDVALUE"]
    #[inline(always)]
    pub fn hexpectedvalue(&mut self) -> HexpectedvalueW<'_, NdrngAis31conf1Spec> {
        HexpectedvalueW::new(self, 16)
    }
}
#[doc = "AIS31 configuration register 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31conf1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31conf1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngAis31conf1Spec;
impl crate::RegisterSpec for NdrngAis31conf1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_ais31conf1::R`](R) reader structure"]
impl crate::Readable for NdrngAis31conf1Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_ais31conf1::W`](W) writer structure"]
impl crate::Writable for NdrngAis31conf1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_AIS31CONF1 to value 0"]
impl crate::Resettable for NdrngAis31conf1Spec {}
