#[doc = "Register `PORTB_DIN` reader"]
pub type R = crate::R<PortbDinSpec>;
#[doc = "Field `DIN` reader - Data input"]
pub type DinR = crate::FieldReader;
impl R {
    #[doc = "Bits 0:4 - Data input"]
    #[inline(always)]
    pub fn din(&self) -> DinR {
        DinR::new((self.bits & 0x1f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PORTB_DIN")
            .field("din", &self.din())
            .finish()
    }
}
#[doc = "data in\n\nYou can [`read`](crate::Reg::read) this register and get [`portb_din::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PortbDinSpec;
impl crate::RegisterSpec for PortbDinSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`portb_din::R`](R) reader structure"]
impl crate::Readable for PortbDinSpec {}
#[doc = "`reset()` method sets PORTB_DIN to value 0"]
impl crate::Resettable for PortbDinSpec {}
