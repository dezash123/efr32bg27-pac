#[doc = "Register `DMACTRL_IEN_CLR` writer"]
pub type W = crate::W<DmactrlIenClrSpec>;
#[doc = "Field `INT_ENCLR` writer - INT_ENCLR"]
pub type IntEnclrW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<DmactrlIenClrSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bits 0:5 - INT_ENCLR"]
    #[inline(always)]
    pub fn int_enclr(&mut self) -> IntEnclrW<'_, DmactrlIenClrSpec> {
        IntEnclrW::new(self, 0)
    }
}
#[doc = "Interrupt enable clear.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_ien_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlIenClrSpec;
impl crate::RegisterSpec for DmactrlIenClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dmactrl_ien_clr::W`](W) writer structure"]
impl crate::Writable for DmactrlIenClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_IEN_CLR to value 0"]
impl crate::Resettable for DmactrlIenClrSpec {}
