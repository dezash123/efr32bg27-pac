#[doc = "Register `PK_HWCONFIG` reader"]
pub type R = crate::R<PkHwconfigSpec>;
#[doc = "Field `MAXOPSIZE` reader - MAXOPSIZE"]
pub type MaxopsizeR = crate::FieldReader<u16>;
#[doc = "Field `NBMULT` reader - NBMULT"]
pub type NbmultR = crate::FieldReader;
#[doc = "Field `PRIMEFIELD` reader - PRIMEFIELD"]
pub type PrimefieldR = crate::BitReader;
#[doc = "Field `BINARYFIELD` reader - BINARYFIELD"]
pub type BinaryfieldR = crate::BitReader;
#[doc = "Field `P256` reader - P256"]
pub type P256R = crate::BitReader;
#[doc = "Field `P384` reader - P384"]
pub type P384R = crate::BitReader;
#[doc = "Field `P521` reader - P521"]
pub type P521R = crate::BitReader;
#[doc = "Field `P192` reader - P192"]
pub type P192R = crate::BitReader;
#[doc = "Field `X25519` reader - X25519"]
pub type X25519R = crate::BitReader;
#[doc = "Field `DISABLECM` reader - DISABLECM"]
pub type DisablecmR = crate::BitReader;
impl R {
    #[doc = "Bits 0:11 - MAXOPSIZE"]
    #[inline(always)]
    pub fn maxopsize(&self) -> MaxopsizeR {
        MaxopsizeR::new((self.bits & 0x0fff) as u16)
    }
    #[doc = "Bits 12:15 - NBMULT"]
    #[inline(always)]
    pub fn nbmult(&self) -> NbmultR {
        NbmultR::new(((self.bits >> 12) & 0x0f) as u8)
    }
    #[doc = "Bit 16 - PRIMEFIELD"]
    #[inline(always)]
    pub fn primefield(&self) -> PrimefieldR {
        PrimefieldR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - BINARYFIELD"]
    #[inline(always)]
    pub fn binaryfield(&self) -> BinaryfieldR {
        BinaryfieldR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 20 - P256"]
    #[inline(always)]
    pub fn p256(&self) -> P256R {
        P256R::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 21 - P384"]
    #[inline(always)]
    pub fn p384(&self) -> P384R {
        P384R::new(((self.bits >> 21) & 1) != 0)
    }
    #[doc = "Bit 22 - P521"]
    #[inline(always)]
    pub fn p521(&self) -> P521R {
        P521R::new(((self.bits >> 22) & 1) != 0)
    }
    #[doc = "Bit 23 - P192"]
    #[inline(always)]
    pub fn p192(&self) -> P192R {
        P192R::new(((self.bits >> 23) & 1) != 0)
    }
    #[doc = "Bit 24 - X25519"]
    #[inline(always)]
    pub fn x25519(&self) -> X25519R {
        X25519R::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 31 - DISABLECM"]
    #[inline(always)]
    pub fn disablecm(&self) -> DisablecmR {
        DisablecmR::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PK_HWCONFIG")
            .field("maxopsize", &self.maxopsize())
            .field("nbmult", &self.nbmult())
            .field("primefield", &self.primefield())
            .field("binaryfield", &self.binaryfield())
            .field("p256", &self.p256())
            .field("p384", &self.p384())
            .field("p521", &self.p521())
            .field("p192", &self.p192())
            .field("x25519", &self.x25519())
            .field("disablecm", &self.disablecm())
            .finish()
    }
}
#[doc = "Hardware configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_hwconfig::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PkHwconfigSpec;
impl crate::RegisterSpec for PkHwconfigSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pk_hwconfig::R`](R) reader structure"]
impl crate::Readable for PkHwconfigSpec {}
#[doc = "`reset()` method sets PK_HWCONFIG to value 0x01f1_1021"]
impl crate::Resettable for PkHwconfigSpec {
    const RESET_VALUE: u32 = 0x01f1_1021;
}
