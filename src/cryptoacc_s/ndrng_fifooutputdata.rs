#[doc = "Register `NDRNG_FIFOOUTPUTDATA` reader"]
pub type R = crate::R<NdrngFifooutputdataSpec>;
#[doc = "Field `FIFOOUTPUTDATA` reader - FIFOOUTPUTDATA"]
pub type FifooutputdataR = crate::FieldReader<u32>;
impl R {
    #[doc = "Bits 0:31 - FIFOOUTPUTDATA"]
    #[inline(always)]
    pub fn fifooutputdata(&self) -> FifooutputdataR {
        FifooutputdataR::new(self.bits)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_FIFOOUTPUTDATA")
            .field("fifooutputdata", &self.fifooutputdata())
            .finish()
    }
}
#[doc = "Read from any address in this range (0x80 to 0xFF) to obtain a random value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifooutputdata::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngFifooutputdataSpec;
impl crate::RegisterSpec for NdrngFifooutputdataSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_fifooutputdata::R`](R) reader structure"]
impl crate::Readable for NdrngFifooutputdataSpec {}
#[doc = "`reset()` method sets NDRNG_FIFOOUTPUTDATA to value 0"]
impl crate::Resettable for NdrngFifooutputdataSpec {}
