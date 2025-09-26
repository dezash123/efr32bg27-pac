#[doc = "Register `NDRNG_AIS31CONF0` reader"]
pub type R = crate::R<NdrngAis31conf0Spec>;
#[doc = "Register `NDRNG_AIS31CONF0` writer"]
pub type W = crate::W<NdrngAis31conf0Spec>;
#[doc = "Field `STARTUPTHRESHOLD` reader - STARTUPTHRESHOLD"]
pub type StartupthresholdR = crate::FieldReader<u16>;
#[doc = "Field `STARTUPTHRESHOLD` writer - STARTUPTHRESHOLD"]
pub type StartupthresholdW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
#[doc = "Field `ONLINETHRESHOLD` reader - ONLINETHRESHOLD"]
pub type OnlinethresholdR = crate::FieldReader<u16>;
#[doc = "Field `ONLINETHRESHOLD` writer - ONLINETHRESHOLD"]
pub type OnlinethresholdW<'a, REG> = crate::FieldWriter<'a, REG, 15, u16>;
impl R {
    #[doc = "Bits 0:14 - STARTUPTHRESHOLD"]
    #[inline(always)]
    pub fn startupthreshold(&self) -> StartupthresholdR {
        StartupthresholdR::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 16:30 - ONLINETHRESHOLD"]
    #[inline(always)]
    pub fn onlinethreshold(&self) -> OnlinethresholdR {
        OnlinethresholdR::new(((self.bits >> 16) & 0x7fff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_AIS31CONF0")
            .field("startupthreshold", &self.startupthreshold())
            .field("onlinethreshold", &self.onlinethreshold())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:14 - STARTUPTHRESHOLD"]
    #[inline(always)]
    pub fn startupthreshold(&mut self) -> StartupthresholdW<'_, NdrngAis31conf0Spec> {
        StartupthresholdW::new(self, 0)
    }
    #[doc = "Bits 16:30 - ONLINETHRESHOLD"]
    #[inline(always)]
    pub fn onlinethreshold(&mut self) -> OnlinethresholdW<'_, NdrngAis31conf0Spec> {
        OnlinethresholdW::new(self, 16)
    }
}
#[doc = "AIS31 configuration register 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31conf0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31conf0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngAis31conf0Spec;
impl crate::RegisterSpec for NdrngAis31conf0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_ais31conf0::R`](R) reader structure"]
impl crate::Readable for NdrngAis31conf0Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_ais31conf0::W`](W) writer structure"]
impl crate::Writable for NdrngAis31conf0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_AIS31CONF0 to value 0"]
impl crate::Resettable for NdrngAis31conf0Spec {}
