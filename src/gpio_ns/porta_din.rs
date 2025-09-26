#[doc = "Register `PORTA_DIN` reader"]
pub type R = crate::R<PortaDinSpec>;
#[doc = "Field `DIN` reader - Data input"]
pub type DinR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:8 - Data input"]
    #[inline(always)]
    pub fn din(&self) -> DinR {
        DinR::new((self.bits & 0x01ff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PORTA_DIN")
            .field("din", &self.din())
            .finish()
    }
}
#[doc = "data in\n\nYou can [`read`](crate::Reg::read) this register and get [`porta_din::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PortaDinSpec;
impl crate::RegisterSpec for PortaDinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`porta_din::R`](R) reader structure"]
impl crate::Readable for PortaDinSpec {}
#[doc = "`reset()` method sets PORTA_DIN to value 0"]
impl crate::Resettable for PortaDinSpec {}
