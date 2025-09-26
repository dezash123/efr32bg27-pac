#[doc = "Register `CCIF` reader"]
pub type R = crate::R<CcifSpec>;
#[doc = "Register `CCIF` writer"]
pub type W = crate::W<CcifSpec>;
#[doc = "Field `EM0OF` reader - EM0 Counter Overflow"]
pub type Em0ofR = crate::BitReader;
#[doc = "Field `EM0OF` writer - EM0 Counter Overflow"]
pub type Em0ofW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EM2OF` reader - EM2 Counter Overflow"]
pub type Em2ofR = crate::BitReader;
#[doc = "Field `EM2OF` writer - EM2 Counter Overflow"]
pub type Em2ofW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EM0CMP` reader - EM0 Counter Compare Match"]
pub type Em0cmpR = crate::BitReader;
#[doc = "Field `EM0CMP` writer - EM0 Counter Compare Match"]
pub type Em0cmpW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EM2CMP` reader - EM2 Counter Compare Match"]
pub type Em2cmpR = crate::BitReader;
#[doc = "Field `EM2CMP` writer - EM2 Counter Compare Match"]
pub type Em2cmpW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - EM0 Counter Overflow"]
    #[inline(always)]
    pub fn em0of(&self) -> Em0ofR {
        Em0ofR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - EM2 Counter Overflow"]
    #[inline(always)]
    pub fn em2of(&self) -> Em2ofR {
        Em2ofR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - EM0 Counter Compare Match"]
    #[inline(always)]
    pub fn em0cmp(&self) -> Em0cmpR {
        Em0cmpR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - EM2 Counter Compare Match"]
    #[inline(always)]
    pub fn em2cmp(&self) -> Em2cmpR {
        Em2cmpR::new(((self.bits >> 3) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCIF")
            .field("em0of", &self.em0of())
            .field("em2of", &self.em2of())
            .field("em0cmp", &self.em0cmp())
            .field("em2cmp", &self.em2cmp())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - EM0 Counter Overflow"]
    #[inline(always)]
    pub fn em0of(&mut self) -> Em0ofW<'_, CcifSpec> {
        Em0ofW::new(self, 0)
    }
    #[doc = "Bit 1 - EM2 Counter Overflow"]
    #[inline(always)]
    pub fn em2of(&mut self) -> Em2ofW<'_, CcifSpec> {
        Em2ofW::new(self, 1)
    }
    #[doc = "Bit 2 - EM0 Counter Compare Match"]
    #[inline(always)]
    pub fn em0cmp(&mut self) -> Em0cmpW<'_, CcifSpec> {
        Em0cmpW::new(self, 2)
    }
    #[doc = "Bit 3 - EM2 Counter Compare Match"]
    #[inline(always)]
    pub fn em2cmp(&mut self) -> Em2cmpW<'_, CcifSpec> {
        Em2cmpW::new(self, 3)
    }
}
#[doc = "Coulomb Counter Interrupt Flag\n\nYou can [`read`](crate::Reg::read) this register and get [`ccif::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccif::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CcifSpec;
impl crate::RegisterSpec for CcifSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccif::R`](R) reader structure"]
impl crate::Readable for CcifSpec {}
#[doc = "`write(|w| ..)` method takes [`ccif::W`](W) writer structure"]
impl crate::Writable for CcifSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCIF to value 0"]
impl crate::Resettable for CcifSpec {}
