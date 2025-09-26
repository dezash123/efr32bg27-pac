#[doc = "Register `DMACTRL_CONFIG` reader"]
pub type R = crate::R<DmactrlConfigSpec>;
#[doc = "Register `DMACTRL_CONFIG` writer"]
pub type W = crate::W<DmactrlConfigSpec>;
#[doc = "Field `FETCH_CTRL_INDIRECT` reader - FETCH_CTRL_INDIRECT"]
pub type FetchCtrlIndirectR = crate::BitReader;
#[doc = "Field `FETCH_CTRL_INDIRECT` writer - FETCH_CTRL_INDIRECT"]
pub type FetchCtrlIndirectW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PUSH_CTRL_INDIRECT` reader - PUSH_CTRL_INDIRECT"]
pub type PushCtrlIndirectR = crate::BitReader;
#[doc = "Field `PUSH_CTRL_INDIRECT` writer - PUSH_CTRL_INDIRECT"]
pub type PushCtrlIndirectW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FETCH_STOP` reader - FETCH_STOP"]
pub type FetchStopR = crate::BitReader;
#[doc = "Field `FETCH_STOP` writer - FETCH_STOP"]
pub type FetchStopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PUSH_STOP` reader - PUSH_STOP"]
pub type PushStopR = crate::BitReader;
#[doc = "Field `PUSH_STOP` writer - PUSH_STOP"]
pub type PushStopW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SOFT_RST` reader - SOFT_RST"]
pub type SoftRstR = crate::BitReader;
#[doc = "Field `SOFT_RST` writer - SOFT_RST"]
pub type SoftRstW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - FETCH_CTRL_INDIRECT"]
    #[inline(always)]
    pub fn fetch_ctrl_indirect(&self) -> FetchCtrlIndirectR {
        FetchCtrlIndirectR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - PUSH_CTRL_INDIRECT"]
    #[inline(always)]
    pub fn push_ctrl_indirect(&self) -> PushCtrlIndirectR {
        PushCtrlIndirectR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - FETCH_STOP"]
    #[inline(always)]
    pub fn fetch_stop(&self) -> FetchStopR {
        FetchStopR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - PUSH_STOP"]
    #[inline(always)]
    pub fn push_stop(&self) -> PushStopR {
        PushStopR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - SOFT_RST"]
    #[inline(always)]
    pub fn soft_rst(&self) -> SoftRstR {
        SoftRstR::new(((self.bits >> 4) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_CONFIG")
            .field("fetch_ctrl_indirect", &self.fetch_ctrl_indirect())
            .field("push_ctrl_indirect", &self.push_ctrl_indirect())
            .field("fetch_stop", &self.fetch_stop())
            .field("push_stop", &self.push_stop())
            .field("soft_rst", &self.soft_rst())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - FETCH_CTRL_INDIRECT"]
    #[inline(always)]
    pub fn fetch_ctrl_indirect(&mut self) -> FetchCtrlIndirectW<'_, DmactrlConfigSpec> {
        FetchCtrlIndirectW::new(self, 0)
    }
    #[doc = "Bit 1 - PUSH_CTRL_INDIRECT"]
    #[inline(always)]
    pub fn push_ctrl_indirect(&mut self) -> PushCtrlIndirectW<'_, DmactrlConfigSpec> {
        PushCtrlIndirectW::new(self, 1)
    }
    #[doc = "Bit 2 - FETCH_STOP"]
    #[inline(always)]
    pub fn fetch_stop(&mut self) -> FetchStopW<'_, DmactrlConfigSpec> {
        FetchStopW::new(self, 2)
    }
    #[doc = "Bit 3 - PUSH_STOP"]
    #[inline(always)]
    pub fn push_stop(&mut self) -> PushStopW<'_, DmactrlConfigSpec> {
        PushStopW::new(self, 3)
    }
    #[doc = "Bit 4 - SOFT_RST"]
    #[inline(always)]
    pub fn soft_rst(&mut self) -> SoftRstW<'_, DmactrlConfigSpec> {
        SoftRstW::new(self, 4)
    }
}
#[doc = "Configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_config::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_config::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlConfigSpec;
impl crate::RegisterSpec for DmactrlConfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_config::R`](R) reader structure"]
impl crate::Readable for DmactrlConfigSpec {}
#[doc = "`write(|w| ..)` method takes [`dmactrl_config::W`](W) writer structure"]
impl crate::Writable for DmactrlConfigSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets DMACTRL_CONFIG to value 0"]
impl crate::Resettable for DmactrlConfigSpec {}
