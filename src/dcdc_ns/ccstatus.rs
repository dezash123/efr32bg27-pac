#[doc = "Register `CCSTATUS` reader"]
pub type R = crate::R<CcstatusSpec>;
#[doc = "Field `CLRBSY` reader - Coulomb Counter Clear Busy"]
pub type ClrbsyR = crate::BitReader;
#[doc = "Field `CCRUNNING` reader - Coulomb Counter Running"]
pub type CcrunningR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - Coulomb Counter Clear Busy"]
    #[inline(always)]
    pub fn clrbsy(&self) -> ClrbsyR {
        ClrbsyR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Coulomb Counter Running"]
    #[inline(always)]
    pub fn ccrunning(&self) -> CcrunningR {
        CcrunningR::new(((self.bits >> 1) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCSTATUS")
            .field("clrbsy", &self.clrbsy())
            .field("ccrunning", &self.ccrunning())
            .finish()
    }
}
#[doc = "Coulomb Counter Status\n\nYou can [`read`](crate::Reg::read) this register and get [`ccstatus::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CcstatusSpec;
impl crate::RegisterSpec for CcstatusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ccstatus::R`](R) reader structure"]
impl crate::Readable for CcstatusSpec {}
#[doc = "`reset()` method sets CCSTATUS to value 0"]
impl crate::Resettable for CcstatusSpec {}
