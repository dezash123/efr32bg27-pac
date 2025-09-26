#[doc = "Register `NDRNG_DISABLEOSC0` reader"]
pub type R = crate::R<NdrngDisableosc0Spec>;
#[doc = "Register `NDRNG_DISABLEOSC0` writer"]
pub type W = crate::W<NdrngDisableosc0Spec>;
#[doc = "Field `DISABLEOSC0` reader - DISABLEOSC0"]
pub type Disableosc0R = crate::FieldReader<u32>;
#[doc = "Field `DISABLEOSC0` writer - DISABLEOSC0"]
pub type Disableosc0W<'a, REG> = crate::FieldWriter<'a, REG, 32, u32>;
impl R {
    #[doc = "Bits 0:31 - DISABLEOSC0"]
    #[inline(always)]
    pub fn disableosc0(&self) -> Disableosc0R {
        Disableosc0R::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_DISABLEOSC0")
            .field("disableosc0", &self.disableosc0())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:31 - DISABLEOSC0"]
    #[inline(always)]
    pub fn disableosc0(&mut self) -> Disableosc0W<'_, NdrngDisableosc0Spec> {
        Disableosc0W::new(self, 0)
    }
}
#[doc = "Disable oscillator rings #0 to #31.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_disableosc0::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_disableosc0::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngDisableosc0Spec;
impl crate::RegisterSpec for NdrngDisableosc0Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_disableosc0::R`](R) reader structure"]
impl crate::Readable for NdrngDisableosc0Spec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_disableosc0::W`](W) writer structure"]
impl crate::Writable for NdrngDisableosc0Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_DISABLEOSC0 to value 0"]
impl crate::Resettable for NdrngDisableosc0Spec {}
