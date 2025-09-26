#[doc = "Register `NDRNG_CONTROL` reader"]
pub type R = crate::R<NdrngControlSpec>;
#[doc = "Register `NDRNG_CONTROL` writer"]
pub type W = crate::W<NdrngControlSpec>;
#[doc = "Field `ENABLE` reader - ENABLE"]
pub type EnableR = crate::BitReader;
#[doc = "Field `ENABLE` writer - ENABLE"]
pub type EnableW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LFSREN` reader - LFSREN"]
pub type LfsrenR = crate::BitReader;
#[doc = "Field `LFSREN` writer - LFSREN"]
pub type LfsrenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `TESTEN` reader - TESTEN"]
pub type TestenR = crate::BitReader;
#[doc = "Field `TESTEN` writer - TESTEN"]
pub type TestenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CONDBYPASS` reader - CONDBYPASS"]
pub type CondbypassR = crate::BitReader;
#[doc = "Field `CONDBYPASS` writer - CONDBYPASS"]
pub type CondbypassW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTENREP` reader - INTENREP"]
pub type IntenrepR = crate::BitReader;
#[doc = "Field `INTENREP` writer - INTENREP"]
pub type IntenrepW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTENPROP` reader - INTENPROP"]
pub type IntenpropR = crate::BitReader;
#[doc = "Field `INTENPROP` writer - INTENPROP"]
pub type IntenpropW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTENFULL` reader - INTENFULL"]
pub type IntenfullR = crate::BitReader;
#[doc = "Field `INTENFULL` writer - INTENFULL"]
pub type IntenfullW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SOFTRST` reader - SOFTRST"]
pub type SoftrstR = crate::BitReader;
#[doc = "Field `SOFTRST` writer - SOFTRST"]
pub type SoftrstW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTENPRE` reader - INTENPRE"]
pub type IntenpreR = crate::BitReader;
#[doc = "Field `INTENPRE` writer - INTENPRE"]
pub type IntenpreW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `INTENALM` reader - INTENALM"]
pub type IntenalmR = crate::BitReader;
#[doc = "Field `INTENALM` writer - INTENALM"]
pub type IntenalmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FORCEACTIVEROS` reader - FORCEACTIVEROS"]
pub type ForceactiverosR = crate::BitReader;
#[doc = "Field `FORCEACTIVEROS` writer - FORCEACTIVEROS"]
pub type ForceactiverosW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HEALTHTESTBYPASS` reader - HEALTHTESTBYPASS"]
pub type HealthtestbypassR = crate::BitReader;
#[doc = "Field `HEALTHTESTBYPASS` writer - HEALTHTESTBYPASS"]
pub type HealthtestbypassW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AIS31BYPASS` reader - AIS31BYPASS"]
pub type Ais31bypassR = crate::BitReader;
#[doc = "Field `AIS31BYPASS` writer - AIS31BYPASS"]
pub type Ais31bypassW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `HEALTHTESTSEL` reader - HEALTHTESTSEL"]
pub type HealthtestselR = crate::BitReader;
#[doc = "Field `HEALTHTESTSEL` writer - HEALTHTESTSEL"]
pub type HealthtestselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AIS31TESTSEL` reader - AIS31TESTSEL"]
pub type Ais31testselR = crate::BitReader;
#[doc = "Field `AIS31TESTSEL` writer - AIS31TESTSEL"]
pub type Ais31testselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `NB128BITBLOCKS` reader - NB128BITBLOCKS"]
pub type Nb128bitblocksR = crate::FieldReader;
#[doc = "Field `NB128BITBLOCKS` writer - NB128BITBLOCKS"]
pub type Nb128bitblocksW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `FIFOWRITESTARTUP` reader - FIFOWRITESTARTUP"]
pub type FifowritestartupR = crate::BitReader;
#[doc = "Field `FIFOWRITESTARTUP` writer - FIFOWRITESTARTUP"]
pub type FifowritestartupW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - ENABLE"]
    #[inline(always)]
    pub fn enable(&self) -> EnableR {
        EnableR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - LFSREN"]
    #[inline(always)]
    pub fn lfsren(&self) -> LfsrenR {
        LfsrenR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - TESTEN"]
    #[inline(always)]
    pub fn testen(&self) -> TestenR {
        TestenR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - CONDBYPASS"]
    #[inline(always)]
    pub fn condbypass(&self) -> CondbypassR {
        CondbypassR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - INTENREP"]
    #[inline(always)]
    pub fn intenrep(&self) -> IntenrepR {
        IntenrepR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - INTENPROP"]
    #[inline(always)]
    pub fn intenprop(&self) -> IntenpropR {
        IntenpropR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 7 - INTENFULL"]
    #[inline(always)]
    pub fn intenfull(&self) -> IntenfullR {
        IntenfullR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - SOFTRST"]
    #[inline(always)]
    pub fn softrst(&self) -> SoftrstR {
        SoftrstR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - INTENPRE"]
    #[inline(always)]
    pub fn intenpre(&self) -> IntenpreR {
        IntenpreR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - INTENALM"]
    #[inline(always)]
    pub fn intenalm(&self) -> IntenalmR {
        IntenalmR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - FORCEACTIVEROS"]
    #[inline(always)]
    pub fn forceactiveros(&self) -> ForceactiverosR {
        ForceactiverosR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - HEALTHTESTBYPASS"]
    #[inline(always)]
    pub fn healthtestbypass(&self) -> HealthtestbypassR {
        HealthtestbypassR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - AIS31BYPASS"]
    #[inline(always)]
    pub fn ais31bypass(&self) -> Ais31bypassR {
        Ais31bypassR::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - HEALTHTESTSEL"]
    #[inline(always)]
    pub fn healthtestsel(&self) -> HealthtestselR {
        HealthtestselR::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - AIS31TESTSEL"]
    #[inline(always)]
    pub fn ais31testsel(&self) -> Ais31testselR {
        Ais31testselR::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bits 16:19 - NB128BITBLOCKS"]
    #[inline(always)]
    pub fn nb128bitblocks(&self) -> Nb128bitblocksR {
        Nb128bitblocksR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bit 20 - FIFOWRITESTARTUP"]
    #[inline(always)]
    pub fn fifowritestartup(&self) -> FifowritestartupR {
        FifowritestartupR::new(((self.bits >> 20) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_CONTROL")
            .field("enable", &self.enable())
            .field("lfsren", &self.lfsren())
            .field("testen", &self.testen())
            .field("condbypass", &self.condbypass())
            .field("intenrep", &self.intenrep())
            .field("intenprop", &self.intenprop())
            .field("intenfull", &self.intenfull())
            .field("softrst", &self.softrst())
            .field("intenpre", &self.intenpre())
            .field("intenalm", &self.intenalm())
            .field("forceactiveros", &self.forceactiveros())
            .field("healthtestbypass", &self.healthtestbypass())
            .field("ais31bypass", &self.ais31bypass())
            .field("healthtestsel", &self.healthtestsel())
            .field("ais31testsel", &self.ais31testsel())
            .field("nb128bitblocks", &self.nb128bitblocks())
            .field("fifowritestartup", &self.fifowritestartup())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - ENABLE"]
    #[inline(always)]
    pub fn enable(&mut self) -> EnableW<'_, NdrngControlSpec> {
        EnableW::new(self, 0)
    }
    #[doc = "Bit 1 - LFSREN"]
    #[inline(always)]
    pub fn lfsren(&mut self) -> LfsrenW<'_, NdrngControlSpec> {
        LfsrenW::new(self, 1)
    }
    #[doc = "Bit 2 - TESTEN"]
    #[inline(always)]
    pub fn testen(&mut self) -> TestenW<'_, NdrngControlSpec> {
        TestenW::new(self, 2)
    }
    #[doc = "Bit 3 - CONDBYPASS"]
    #[inline(always)]
    pub fn condbypass(&mut self) -> CondbypassW<'_, NdrngControlSpec> {
        CondbypassW::new(self, 3)
    }
    #[doc = "Bit 4 - INTENREP"]
    #[inline(always)]
    pub fn intenrep(&mut self) -> IntenrepW<'_, NdrngControlSpec> {
        IntenrepW::new(self, 4)
    }
    #[doc = "Bit 5 - INTENPROP"]
    #[inline(always)]
    pub fn intenprop(&mut self) -> IntenpropW<'_, NdrngControlSpec> {
        IntenpropW::new(self, 5)
    }
    #[doc = "Bit 7 - INTENFULL"]
    #[inline(always)]
    pub fn intenfull(&mut self) -> IntenfullW<'_, NdrngControlSpec> {
        IntenfullW::new(self, 7)
    }
    #[doc = "Bit 8 - SOFTRST"]
    #[inline(always)]
    pub fn softrst(&mut self) -> SoftrstW<'_, NdrngControlSpec> {
        SoftrstW::new(self, 8)
    }
    #[doc = "Bit 9 - INTENPRE"]
    #[inline(always)]
    pub fn intenpre(&mut self) -> IntenpreW<'_, NdrngControlSpec> {
        IntenpreW::new(self, 9)
    }
    #[doc = "Bit 10 - INTENALM"]
    #[inline(always)]
    pub fn intenalm(&mut self) -> IntenalmW<'_, NdrngControlSpec> {
        IntenalmW::new(self, 10)
    }
    #[doc = "Bit 11 - FORCEACTIVEROS"]
    #[inline(always)]
    pub fn forceactiveros(&mut self) -> ForceactiverosW<'_, NdrngControlSpec> {
        ForceactiverosW::new(self, 11)
    }
    #[doc = "Bit 12 - HEALTHTESTBYPASS"]
    #[inline(always)]
    pub fn healthtestbypass(&mut self) -> HealthtestbypassW<'_, NdrngControlSpec> {
        HealthtestbypassW::new(self, 12)
    }
    #[doc = "Bit 13 - AIS31BYPASS"]
    #[inline(always)]
    pub fn ais31bypass(&mut self) -> Ais31bypassW<'_, NdrngControlSpec> {
        Ais31bypassW::new(self, 13)
    }
    #[doc = "Bit 14 - HEALTHTESTSEL"]
    #[inline(always)]
    pub fn healthtestsel(&mut self) -> HealthtestselW<'_, NdrngControlSpec> {
        HealthtestselW::new(self, 14)
    }
    #[doc = "Bit 15 - AIS31TESTSEL"]
    #[inline(always)]
    pub fn ais31testsel(&mut self) -> Ais31testselW<'_, NdrngControlSpec> {
        Ais31testselW::new(self, 15)
    }
    #[doc = "Bits 16:19 - NB128BITBLOCKS"]
    #[inline(always)]
    pub fn nb128bitblocks(&mut self) -> Nb128bitblocksW<'_, NdrngControlSpec> {
        Nb128bitblocksW::new(self, 16)
    }
    #[doc = "Bit 20 - FIFOWRITESTARTUP"]
    #[inline(always)]
    pub fn fifowritestartup(&mut self) -> FifowritestartupW<'_, NdrngControlSpec> {
        FifowritestartupW::new(self, 20)
    }
}
#[doc = "Control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_control::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_control::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngControlSpec;
impl crate::RegisterSpec for NdrngControlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_control::R`](R) reader structure"]
impl crate::Readable for NdrngControlSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_control::W`](W) writer structure"]
impl crate::Writable for NdrngControlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_CONTROL to value 0"]
impl crate::Resettable for NdrngControlSpec {}
