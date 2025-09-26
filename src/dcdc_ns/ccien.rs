#[doc = "Register `CCIEN` reader"]
pub type R = crate::R<CcienSpec>;
#[doc = "Register `CCIEN` writer"]
pub type W = crate::W<CcienSpec>;
#[doc = "Field `EM0OF` reader - Clmb Cntr EM0 Overflow Interrupt Enable"]
pub type Em0ofR = crate::BitReader;
#[doc = "Field `EM0OF` writer - Clmb Cntr EM0 Overflow Interrupt Enable"]
pub type Em0ofW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EM2OF` reader - Clmb Cntr EM2 Overflow Interrupt Enable"]
pub type Em2ofR = crate::BitReader;
#[doc = "Field `EM2OF` writer - Clmb Cntr EM2 Overflow Interrupt Enable"]
pub type Em2ofW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EM0CMP` reader - Clmb Cntr EM0 Cmp Match Interrupt Enable"]
pub type Em0cmpR = crate::BitReader;
#[doc = "Field `EM0CMP` writer - Clmb Cntr EM0 Cmp Match Interrupt Enable"]
pub type Em0cmpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EM2CMP` reader - Clmb Cntr EM2 Cmp Match Interrupt Enable"]
pub type Em2cmpR = crate::BitReader;
#[doc = "Field `EM2CMP` writer - Clmb Cntr EM2 Cmp Match Interrupt Enable"]
pub type Em2cmpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - Clmb Cntr EM0 Overflow Interrupt Enable"]
    #[inline(always)]
    pub fn em0of(&self) -> Em0ofR {
        Em0ofR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Clmb Cntr EM2 Overflow Interrupt Enable"]
    #[inline(always)]
    pub fn em2of(&self) -> Em2ofR {
        Em2ofR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Clmb Cntr EM0 Cmp Match Interrupt Enable"]
    #[inline(always)]
    pub fn em0cmp(&self) -> Em0cmpR {
        Em0cmpR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Clmb Cntr EM2 Cmp Match Interrupt Enable"]
    #[inline(always)]
    pub fn em2cmp(&self) -> Em2cmpR {
        Em2cmpR::new(((self.bits >> 3) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCIEN")
            .field("em0of", &self.em0of())
            .field("em2of", &self.em2of())
            .field("em0cmp", &self.em0cmp())
            .field("em2cmp", &self.em2cmp())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - Clmb Cntr EM0 Overflow Interrupt Enable"]
    #[inline(always)]
    pub fn em0of(&mut self) -> Em0ofW<'_, CcienSpec> {
        Em0ofW::new(self, 0)
    }
    #[doc = "Bit 1 - Clmb Cntr EM2 Overflow Interrupt Enable"]
    #[inline(always)]
    pub fn em2of(&mut self) -> Em2ofW<'_, CcienSpec> {
        Em2ofW::new(self, 1)
    }
    #[doc = "Bit 2 - Clmb Cntr EM0 Cmp Match Interrupt Enable"]
    #[inline(always)]
    pub fn em0cmp(&mut self) -> Em0cmpW<'_, CcienSpec> {
        Em0cmpW::new(self, 2)
    }
    #[doc = "Bit 3 - Clmb Cntr EM2 Cmp Match Interrupt Enable"]
    #[inline(always)]
    pub fn em2cmp(&mut self) -> Em2cmpW<'_, CcienSpec> {
        Em2cmpW::new(self, 3)
    }
}
#[doc = "Coulomb Counter Interrupt Enable\n\nYou can [`read`](crate::Reg::read) this register and get [`ccien::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccien::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CcienSpec;
impl crate::RegisterSpec for CcienSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccien::R`](R) reader structure"]
impl crate::Readable for CcienSpec {}
#[doc = "`write(|w| ..)` method takes [`ccien::W`](W) writer structure"]
impl crate::Writable for CcienSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCIEN to value 0"]
impl crate::Resettable for CcienSpec {}
