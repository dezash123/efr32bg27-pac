#[doc = "Register `RXDATAP` reader"]
pub type R = crate::R<RxdatapSpec>;
#[doc = "Field `RXDATAP` reader - RX Data Peek"]
pub type RxdatapR = crate::FieldReader<u16>;
impl R {
    #[doc = "Bits 0:15 - RX Data Peek"]
    #[inline(always)]
    pub fn rxdatap(&self) -> RxdatapR {
        RxdatapR::new((self.bits & 0xffff) as u16)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("RXDATAP")
            .field("rxdatap", &self.rxdatap())
            .finish()
    }
}
#[doc = "No Description\n\nYou can [`read`](crate::Reg::read) this register and get [`rxdatap::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct RxdatapSpec;
impl crate::RegisterSpec for RxdatapSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`rxdatap::R`](R) reader structure"]
impl crate::Readable for RxdatapSpec {}
#[doc = "`reset()` method sets RXDATAP to value 0"]
impl crate::Resettable for RxdatapSpec {}
