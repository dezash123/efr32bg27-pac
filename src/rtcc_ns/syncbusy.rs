#[doc = "Register `SYNCBUSY` reader"]
pub type R = crate::R<SyncbusySpec>;
#[doc = "Field `START` reader - Sync busy for START"]
pub type StartR = crate::BitReader;
#[doc = "Field `STOP` reader - Sync busy for STOP"]
pub type StopR = crate::BitReader;
#[doc = "Field `PRECNT` reader - Sync busy for PRECNT"]
pub type PrecntR = crate::BitReader;
#[doc = "Field `CNT` reader - Sync busy for CNT"]
pub type CntR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Sync busy for START"]
    #[inline(always)]
    pub fn start(&self) -> StartR {
        StartR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Sync busy for STOP"]
    #[inline(always)]
    pub fn stop(&self) -> StopR {
        StopR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Sync busy for PRECNT"]
    #[inline(always)]
    pub fn precnt(&self) -> PrecntR {
        PrecntR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Sync busy for CNT"]
    #[inline(always)]
    pub fn cnt(&self) -> CntR {
        CntR::new(((self.bits >> 3) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("SYNCBUSY")
            .field("start", &self.start())
            .field("stop", &self.stop())
            .field("precnt", &self.precnt())
            .field("cnt", &self.cnt())
            .finish()
    }
}
#[doc = "No Description\n\nYou can [`read`](crate::Reg::read) this register and get [`syncbusy::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct SyncbusySpec;
impl crate::RegisterSpec for SyncbusySpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`syncbusy::R`](R) reader structure"]
impl crate::Readable for SyncbusySpec {}
#[doc = "`reset()` method sets SYNCBUSY to value 0"]
impl crate::Resettable for SyncbusySpec {}
