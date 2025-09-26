#[doc = "Register `PK_CONTROL` writer"]
pub type W = crate::W<PkControlSpec>;
#[doc = "Field `START` writer - START"]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLEARIRQ` writer - CLEARIRQ"]
pub type ClearirqW<'a, REG> = crate::BitWriter<'a, REG>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<PkControlSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bit 0 - START"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, PkControlSpec> {
        StartW::new(self, 0)
    }
    #[doc = "Bit 1 - CLEARIRQ"]
    #[inline(always)]
    pub fn clearirq(&mut self) -> ClearirqW<'_, PkControlSpec> {
        ClearirqW::new(self, 1)
    }
}
#[doc = "Command register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_control::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PkControlSpec;
impl crate::RegisterSpec for PkControlSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`pk_control::W`](W) writer structure"]
impl crate::Writable for PkControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PK_CONTROL to value 0"]
impl crate::Resettable for PkControlSpec {}
