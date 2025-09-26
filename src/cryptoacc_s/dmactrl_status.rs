#[doc = "Register `DMACTRL_STATUS` reader"]
pub type R = crate::R<DmactrlStatusSpec>;
#[doc = "Field `FETCH_BUSY` reader - FETCH_BUSY"]
pub type FetchBusyR = crate::BitReader;
#[doc = "Field `PUSH_BUSY` reader - PUSH_BUSY"]
pub type PushBusyR = crate::BitReader;
#[doc = "Field `FETCH_NOT_EMPTY` reader - FETCH_NOT_EMPTY"]
pub type FetchNotEmptyR = crate::BitReader;
#[doc = "Field `PUSH_WAITINGFIFO` reader - PUSH_WAITINGFIFO"]
pub type PushWaitingfifoR = crate::BitReader;
#[doc = "Field `SOFT_RST_BUSY` reader - SOFT_RST_BUSY"]
pub type SoftRstBusyR = crate::BitReader;
#[doc = "Field `PUSH_NBDATA` reader - PUSH_NBDATA"]
pub type PushNbdataR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bit 0 - FETCH_BUSY"]
    #[inline(always)]
    pub fn fetch_busy(&self) -> FetchBusyR {
        FetchBusyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - PUSH_BUSY"]
    #[inline(always)]
    pub fn push_busy(&self) -> PushBusyR {
        PushBusyR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 4 - FETCH_NOT_EMPTY"]
    #[inline(always)]
    pub fn fetch_not_empty(&self) -> FetchNotEmptyR {
        FetchNotEmptyR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - PUSH_WAITINGFIFO"]
    #[inline(always)]
    pub fn push_waitingfifo(&self) -> PushWaitingfifoR {
        PushWaitingfifoR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - SOFT_RST_BUSY"]
    #[inline(always)]
    pub fn soft_rst_busy(&self) -> SoftRstBusyR {
        SoftRstBusyR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bits 16:31 - PUSH_NBDATA"]
    #[inline(always)]
    pub fn push_nbdata(&self) -> PushNbdataR {
        PushNbdataR::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("DMACTRL_STATUS")
            .field("fetch_busy", &self.fetch_busy())
            .field("push_busy", &self.push_busy())
            .field("fetch_not_empty", &self.fetch_not_empty())
            .field("push_waitingfifo", &self.push_waitingfifo())
            .field("soft_rst_busy", &self.soft_rst_busy())
            .field("push_nbdata", &self.push_nbdata())
            .finish()
    }
}
#[doc = "Status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct DmactrlStatusSpec;
impl crate::RegisterSpec for DmactrlStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`dmactrl_status::R`](R) reader structure"]
impl crate::Readable for DmactrlStatusSpec {}
#[doc = "`reset()` method sets DMACTRL_STATUS to value 0"]
impl crate::Resettable for DmactrlStatusSpec {}
