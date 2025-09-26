#[doc = "Register `NDRNG_HWCONFIG` reader"]
pub type R = crate::R<NdrngHwconfigSpec>;
#[doc = "Field `NUMBOFRINGS` reader - NUMBOFRINGS"]
pub type NumbofringsR = crate::FieldReader;
#[doc = "Field `AIS31` reader - AIS31"]
pub type Ais31R = crate::BitReader;
#[doc = "Field `AIS31FULL` reader - AIS31FULL"]
pub type Ais31fullR = crate::BitReader;
impl R {
    #[doc = "Bits 0:7 - NUMBOFRINGS"]
    #[inline(always)]
    pub fn numbofrings(&self) -> NumbofringsR {
        NumbofringsR::new((self.bits & 0xff) as u8)
    }
    #[doc = "Bit 8 - AIS31"]
    #[inline(always)]
    pub fn ais31(&self) -> Ais31R {
        Ais31R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - AIS31FULL"]
    #[inline(always)]
    pub fn ais31full(&self) -> Ais31fullR {
        Ais31fullR::new(((self.bits >> 9) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_HWCONFIG")
            .field("numbofrings", &self.numbofrings())
            .field("ais31", &self.ais31())
            .field("ais31full", &self.ais31full())
            .finish()
    }
}
#[doc = "Hardware configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_hwconfig::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngHwconfigSpec;
impl crate::RegisterSpec for NdrngHwconfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_hwconfig::R`](R) reader structure"]
impl crate::Readable for NdrngHwconfigSpec {}
#[doc = "`reset()` method sets NDRNG_HWCONFIG to value 0x0317"]
impl crate::Resettable for NdrngHwconfigSpec {
    const RESET_VALUE: u32 = 0x0317;
}
