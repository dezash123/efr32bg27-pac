#[doc = "Register `BOOSTCTRL` reader"]
pub type R = crate::R<BoostctrlSpec>;
#[doc = "Register `BOOSTCTRL` writer"]
pub type W = crate::W<BoostctrlSpec>;
#[doc = "Field `BOOSTENCTRL` reader - BOOST_EN Control"]
pub type BoostenctrlR = crate::BitReader;
#[doc = "Field `BOOSTENCTRL` writer - BOOST_EN Control"]
pub type BoostenctrlW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - BOOST_EN Control"]
    #[inline(always)]
    pub fn boostenctrl(&self) -> BoostenctrlR {
        BoostenctrlR::new((self.bits & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BOOSTCTRL")
            .field("boostenctrl", &self.boostenctrl())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - BOOST_EN Control"]
    #[inline(always)]
    pub fn boostenctrl(&mut self) -> BoostenctrlW<'_, BoostctrlSpec> {
        BoostenctrlW::new(self, 0)
    }
}
#[doc = "No Description\n\nYou can [`read`](crate::Reg::read) this register and get [`boostctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`boostctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BoostctrlSpec;
impl crate::RegisterSpec for BoostctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`boostctrl::R`](R) reader structure"]
impl crate::Readable for BoostctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`boostctrl::W`](W) writer structure"]
impl crate::Writable for BoostctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BOOSTCTRL to value 0x01"]
impl crate::Resettable for BoostctrlSpec {
    const RESET_VALUE: u32 = 0x01;
}
