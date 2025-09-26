#[doc = "Register `PK_STATUS` reader"]
pub type R = crate::R<PkStatusSpec>;
#[doc = "Field `FAILPTR` reader - FAILPTR"]
pub type FailptrR = crate::FieldReader;
#[doc = "Field `ERRORFLAGS` reader - ERRORFLAGS"]
pub type ErrorflagsR = crate::FieldReader<u16>;
#[doc = "Field `PK_BUSY` reader - PK_BUSY"]
pub type PkBusyR = crate::BitReader;
#[doc = "Field `INTRPTSTATUS` reader - INTRPTSTATUS"]
pub type IntrptstatusR = crate::BitReader;
impl R {
    #[doc = "Bits 0:3 - FAILPTR"]
    #[inline(always)]
    pub fn failptr(&self) -> FailptrR {
        FailptrR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:15 - ERRORFLAGS"]
    #[inline(always)]
    pub fn errorflags(&self) -> ErrorflagsR {
        ErrorflagsR::new(((self.bits >> 4) & 0x0fff) as u16)
    }
    #[doc = "Bit 16 - PK_BUSY"]
    #[inline(always)]
    pub fn pk_busy(&self) -> PkBusyR {
        PkBusyR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - INTRPTSTATUS"]
    #[inline(always)]
    pub fn intrptstatus(&self) -> IntrptstatusR {
        IntrptstatusR::new(((self.bits >> 17) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PK_STATUS")
            .field("failptr", &self.failptr())
            .field("errorflags", &self.errorflags())
            .field("pk_busy", &self.pk_busy())
            .field("intrptstatus", &self.intrptstatus())
            .finish()
    }
}
#[doc = "Status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_status::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PkStatusSpec;
impl crate::RegisterSpec for PkStatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pk_status::R`](R) reader structure"]
impl crate::Readable for PkStatusSpec {}
#[doc = "`reset()` method sets PK_STATUS to value 0"]
impl crate::Resettable for PkStatusSpec {}
