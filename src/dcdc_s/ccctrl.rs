#[doc = "Register `CCCTRL` reader"]
pub type R = crate::R<CcctrlSpec>;
#[doc = "Register `CCCTRL` writer"]
pub type W = crate::W<CcctrlSpec>;
#[doc = "Field `CCEN` reader - Coulomb Counter Enable"]
pub type CcenR = crate::BitReader;
#[doc = "Field `CCEN` writer - Coulomb Counter Enable"]
pub type CcenW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Coulomb Counter Enable"]
    #[inline(always)]
    pub fn ccen(&self) -> CcenR {
        CcenR::new((self.bits & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCCTRL")
            .field("ccen", &self.ccen())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Coulomb Counter Enable"]
    #[inline(always)]
    pub fn ccen(&mut self) -> CcenW<'_, CcctrlSpec> {
        CcenW::new(self, 0)
    }
}
#[doc = "Coulomb Counter Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`ccctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CcctrlSpec;
impl crate::RegisterSpec for CcctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccctrl::R`](R) reader structure"]
impl crate::Readable for CcctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`ccctrl::W`](W) writer structure"]
impl crate::Writable for CcctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCCTRL to value 0"]
impl crate::Resettable for CcctrlSpec {}
