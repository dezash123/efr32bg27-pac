#[doc = "Register `CCTHR` reader"]
pub type R = crate::R<CcthrSpec>;
#[doc = "Register `CCTHR` writer"]
pub type W = crate::W<CcthrSpec>;
#[doc = "Field `EM0CNT` reader - Coulomb Counter EM0 Threshold"]
pub type Em0cntR = crate::FieldReader<u16>;
#[doc = "Field `EM0CNT` writer - Coulomb Counter EM0 Threshold"]
pub type Em0cntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `EM2CNT` reader - Coulomb Counter EM2 Threshold"]
pub type Em2cntR = crate::FieldReader<u16>;
#[doc = "Field `EM2CNT` writer - Coulomb Counter EM2 Threshold"]
pub type Em2cntW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
impl R {
    #[doc = "Bits 0:15 - Coulomb Counter EM0 Threshold"]
    #[inline(always)]
    pub fn em0cnt(&self) -> Em0cntR {
        Em0cntR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Coulomb Counter EM2 Threshold"]
    #[inline(always)]
    pub fn em2cnt(&self) -> Em2cntR {
        Em2cntR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCTHR")
            .field("em0cnt", &self.em0cnt())
            .field("em2cnt", &self.em2cnt())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - Coulomb Counter EM0 Threshold"]
    #[inline(always)]
    pub fn em0cnt(&mut self) -> Em0cntW<'_, CcthrSpec> {
        Em0cntW::new(self, 0)
    }
    #[doc = "Bits 16:31 - Coulomb Counter EM2 Threshold"]
    #[inline(always)]
    pub fn em2cnt(&mut self) -> Em2cntW<'_, CcthrSpec> {
        Em2cntW::new(self, 16)
    }
}
#[doc = "Coulomb Counter Threshold Reg\n\nYou can [`read`](crate::Reg::read) this register and get [`ccthr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ccthr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CcthrSpec;
impl crate::RegisterSpec for CcthrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccthr::R`](R) reader structure"]
impl crate::Readable for CcthrSpec {}
#[doc = "`write(|w| ..)` method takes [`ccthr::W`](W) writer structure"]
impl crate::Writable for CcthrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCTHR to value 0x0001_0001"]
impl crate::Resettable for CcthrSpec {
    const RESET_VALUE: u32 = 0x0001_0001;
}
