#[doc = "Register `DMACTRL_IEN_SET` writer"]
pub type W = crate::W<DmactrlIenSetSpec>;
#[doc = "Field `INT_ENSET` writer - INT_ENSET"]
pub type IntEnsetW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<DmactrlIenSetSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bits 0:5 - INT_ENSET"]
    #[inline(always)]
    pub fn int_enset(&mut self) -> IntEnsetW<'_, DmactrlIenSetSpec> {
        IntEnsetW::new(self, 0)
    }
}
#[doc = "Interrupt enable set.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_ien_set::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlIenSetSpec;
impl crate::RegisterSpec for DmactrlIenSetSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dmactrl_ien_set::W`](W) writer structure"]
impl crate::Writable for DmactrlIenSetSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_IEN_SET to value 0"]
impl crate::Resettable for DmactrlIenSetSpec {}
