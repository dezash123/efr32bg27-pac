#[doc = "Register `DMACTRL_IEN` reader"]
pub type R = crate::R<DmactrlIenSpec>;
#[doc = "Register `DMACTRL_IEN` writer"]
pub type W = crate::W<DmactrlIenSpec>;
#[doc = "Field `INT_EN` reader - INT_EN"]
pub type IntEnR = crate::FieldReader;
#[doc = "Field `INT_EN` writer - INT_EN"]
pub type IntEnW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
impl R {
    #[doc = "Bits 0:5 - INT_EN"]
    #[inline(always)]
    pub fn int_en(&self) -> IntEnR {
        IntEnR::new((self.bits & 0x3f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_IEN")
            .field("int_en", &self.int_en())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:5 - INT_EN"]
    #[inline(always)]
    pub fn int_en(&mut self) -> IntEnW<'_, DmactrlIenSpec> {
        IntEnW::new(self, 0)
    }
}
#[doc = "Interrupt enable.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_ien::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_ien::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlIenSpec;
impl crate::RegisterSpec for DmactrlIenSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_ien::R`](R) reader structure"]
impl crate::Readable for DmactrlIenSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_ien::W`](W) writer structure"]
impl crate::Writable for DmactrlIenSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_IEN to value 0"]
impl crate::Resettable for DmactrlIenSpec {}
