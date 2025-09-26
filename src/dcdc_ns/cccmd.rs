#[doc = "Register `CCCMD` writer"]
pub type W = crate::W<CccmdSpec>;
#[doc = "Field `START` writer - Start CC"]
pub type StartW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STOP` writer - Stop CC"]
pub type StopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CLR` writer - Clear CC"]
pub type ClrW<'a, REG> = crate::BitWriter<'a, REG>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<CccmdSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bit 0 - Start CC"]
    #[inline(always)]
    pub fn start(&mut self) -> StartW<'_, CccmdSpec> {
        StartW::new(self, 0)
    }
    #[doc = "Bit 1 - Stop CC"]
    #[inline(always)]
    pub fn stop(&mut self) -> StopW<'_, CccmdSpec> {
        StopW::new(self, 1)
    }
    #[doc = "Bit 2 - Clear CC"]
    #[inline(always)]
    pub fn clr(&mut self) -> ClrW<'_, CccmdSpec> {
        ClrW::new(self, 2)
    }
}
#[doc = "Coulomb Counter Command Register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cccmd::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CccmdSpec;
impl crate::RegisterSpec for CccmdSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`cccmd::W`](W) writer structure"]
impl crate::Writable for CccmdSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCCMD to value 0"]
impl crate::Resettable for CccmdSpec {}
