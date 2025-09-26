#[doc = "Register `NDRNG_INITWAITVAL` reader"]
pub type R = crate::R<NdrngInitwaitvalSpec>;
#[doc = "Register `NDRNG_INITWAITVAL` writer"]
pub type W = crate::W<NdrngInitwaitvalSpec>;
#[doc = "Field `INITWAITVAL` reader - INITWAITVAL"]
pub type InitwaitvalR = crate::FieldReader<u16>;
#[doc = "Field `INITWAITVAL` writer - INITWAITVAL"]
pub type InitwaitvalW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - INITWAITVAL"]
    #[inline(always)]
    pub fn initwaitval(&self) -> InitwaitvalR {
        InitwaitvalR::new((self.bits & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_INITWAITVAL")
            .field("initwaitval", &self.initwaitval())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - INITWAITVAL"]
    #[inline(always)]
    pub fn initwaitval(&mut self) -> InitwaitvalW<'_, NdrngInitwaitvalSpec> {
        InitwaitvalW::new(self, 0)
    }
}
#[doc = "Initial wait counter value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_initwaitval::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_initwaitval::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngInitwaitvalSpec;
impl crate::RegisterSpec for NdrngInitwaitvalSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_initwaitval::R`](R) reader structure"]
impl crate::Readable for NdrngInitwaitvalSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_initwaitval::W`](W) writer structure"]
impl crate::Writable for NdrngInitwaitvalSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_INITWAITVAL to value 0xffff"]
impl crate::Resettable for NdrngInitwaitvalSpec {
    const RESET_VALUE: u32 = 0xffff;
}
