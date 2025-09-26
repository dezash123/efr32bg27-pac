#[doc = "Register `DMACTRL_IF_CLR` writer"]
pub type W = crate::W<DmactrlIfClrSpec>;
#[doc = "Field `INT_STATCLR` writer - INT_STATCLR"]
pub type IntStatclrW<'a, REG> = crate::FieldWriter<'a, REG, 6>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<DmactrlIfClrSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bits 0:5 - INT_STATCLR"]
    #[inline(always)]
    pub fn int_statclr(&mut self) -> IntStatclrW<'_, DmactrlIfClrSpec> {
        IntStatclrW::new(self, 0)
    }
}
#[doc = "Interrupt status clear.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_if_clr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlIfClrSpec;
impl crate::RegisterSpec for DmactrlIfClrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`dmactrl_if_clr::W`](W) writer structure"]
impl crate::Writable for DmactrlIfClrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_IF_CLR to value 0"]
impl crate::Resettable for DmactrlIfClrSpec {}
