#[doc = "Register `NDRNG_STATUS` reader"]
pub type R = crate::R<NdrngStatusSpec>;
#[doc = "Register `NDRNG_STATUS` writer"]
pub type W = crate::W<NdrngStatusSpec>;
#[doc = "Field `TESTDATABUSY` reader - TESTDATABUSY"]
pub type TestdatabusyR = crate::BitReader;
#[doc = "Field `TESTDATABUSY` writer - TESTDATABUSY"]
pub type TestdatabusyW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STATE` reader - STATE"]
pub type StateR = crate::FieldReader;
#[doc = "Field `STATE` writer - STATE"]
pub type StateW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `REPFAIL` reader - REPFAIL"]
pub type RepfailR = crate::BitReader;
#[doc = "Field `REPFAIL` writer - REPFAIL"]
pub type RepfailW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PROPFAIL` reader - PROPFAIL"]
pub type PropfailR = crate::BitReader;
#[doc = "Field `PROPFAIL` writer - PROPFAIL"]
pub type PropfailW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FULLINT` reader - FULLINT"]
pub type FullintR = crate::BitReader;
#[doc = "Field `FULLINT` writer - FULLINT"]
pub type FullintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PREINT` reader - PREINT"]
pub type PreintR = crate::BitReader;
#[doc = "Field `PREINT` writer - PREINT"]
pub type PreintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ALMINT` reader - ALMINT"]
pub type AlmintR = crate::BitReader;
#[doc = "Field `ALMINT` writer - ALMINT"]
pub type AlmintW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `STARTUPFAIL` reader - STARTUPFAIL"]
pub type StartupfailR = crate::BitReader;
#[doc = "Field `STARTUPFAIL` writer - STARTUPFAIL"]
pub type StartupfailW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FIFOACCFAIL` reader - FIFOACCFAIL"]
pub type FifoaccfailR = crate::BitReader;
#[doc = "Field `FIFOACCFAIL` writer - FIFOACCFAIL"]
pub type FifoaccfailW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - TESTDATABUSY"]
    #[inline(always)]
    pub fn testdatabusy(&self) -> TestdatabusyR {
        TestdatabusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - STATE"]
    #[inline(always)]
    pub fn state(&self) -> StateR {
        StateR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 4 - REPFAIL"]
    #[inline(always)]
    pub fn repfail(&self) -> RepfailR {
        RepfailR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - PROPFAIL"]
    #[inline(always)]
    pub fn propfail(&self) -> PropfailR {
        PropfailR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 7 - FULLINT"]
    #[inline(always)]
    pub fn fullint(&self) -> FullintR {
        FullintR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - PREINT"]
    #[inline(always)]
    pub fn preint(&self) -> PreintR {
        PreintR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - ALMINT"]
    #[inline(always)]
    pub fn almint(&self) -> AlmintR {
        AlmintR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - STARTUPFAIL"]
    #[inline(always)]
    pub fn startupfail(&self) -> StartupfailR {
        StartupfailR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - FIFOACCFAIL"]
    #[inline(always)]
    pub fn fifoaccfail(&self) -> FifoaccfailR {
        FifoaccfailR::new(((self.bits >> 11) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_STATUS")
            .field("testdatabusy", &self.testdatabusy())
            .field("state", &self.state())
            .field("repfail", &self.repfail())
            .field("propfail", &self.propfail())
            .field("fullint", &self.fullint())
            .field("preint", &self.preint())
            .field("almint", &self.almint())
            .field("startupfail", &self.startupfail())
            .field("fifoaccfail", &self.fifoaccfail())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - TESTDATABUSY"]
    #[inline(always)]
    pub fn testdatabusy(&mut self) -> TestdatabusyW<'_, NdrngStatusSpec> {
        TestdatabusyW::new(self, 0)
    }
    #[doc = "Bits 1:3 - STATE"]
    #[inline(always)]
    pub fn state(&mut self) -> StateW<'_, NdrngStatusSpec> {
        StateW::new(self, 1)
    }
    #[doc = "Bit 4 - REPFAIL"]
    #[inline(always)]
    pub fn repfail(&mut self) -> RepfailW<'_, NdrngStatusSpec> {
        RepfailW::new(self, 4)
    }
    #[doc = "Bit 5 - PROPFAIL"]
    #[inline(always)]
    pub fn propfail(&mut self) -> PropfailW<'_, NdrngStatusSpec> {
        PropfailW::new(self, 5)
    }
    #[doc = "Bit 7 - FULLINT"]
    #[inline(always)]
    pub fn fullint(&mut self) -> FullintW<'_, NdrngStatusSpec> {
        FullintW::new(self, 7)
    }
    #[doc = "Bit 8 - PREINT"]
    #[inline(always)]
    pub fn preint(&mut self) -> PreintW<'_, NdrngStatusSpec> {
        PreintW::new(self, 8)
    }
    #[doc = "Bit 9 - ALMINT"]
    #[inline(always)]
    pub fn almint(&mut self) -> AlmintW<'_, NdrngStatusSpec> {
        AlmintW::new(self, 9)
    }
    #[doc = "Bit 10 - STARTUPFAIL"]
    #[inline(always)]
    pub fn startupfail(&mut self) -> StartupfailW<'_, NdrngStatusSpec> {
        StartupfailW::new(self, 10)
    }
    #[doc = "Bit 11 - FIFOACCFAIL"]
    #[inline(always)]
    pub fn fifoaccfail(&mut self) -> FifoaccfailW<'_, NdrngStatusSpec> {
        FifoaccfailW::new(self, 11)
    }
}
#[doc = "Status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngStatusSpec;
impl crate::RegisterSpec for NdrngStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_status::R`](R) reader structure"]
impl crate::Readable for NdrngStatusSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_status::W`](W) writer structure"]
impl crate::Writable for NdrngStatusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_STATUS to value 0"]
impl crate::Resettable for NdrngStatusSpec {}
