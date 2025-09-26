#[doc = "Register `PORTC_DIN` reader"]
pub type R = crate::R<PortcDinSpec>;
#[doc = "Field `DIN` reader - Data input"]
pub type DinR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:7 - Data input"]
    #[inline(always)]
    pub fn din(&self) -> DinR {
        DinR::new((self.bits & 0xff) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PORTC_DIN")
            .field("din", &self.din())
            .finish()
    }
}
#[doc = "data in\n\nYou can [`read`](crate::Reg::read) this register and get [`portc_din::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PortcDinSpec;
impl crate::RegisterSpec for PortcDinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`portc_din::R`](R) reader structure"]
impl crate::Readable for PortcDinSpec {}
#[doc = "`reset()` method sets PORTC_DIN to value 0"]
impl crate::Resettable for PortcDinSpec {}
