#[doc = "Register `INCLIPS_HWCFG` reader"]
pub type R = crate::R<InclipsHwcfgSpec>;
#[doc = "Field `G_INCLUDEAES` reader - G_INCLUDEAES"]
pub type GIncludeaesR = crate::BitReader;
#[doc = "Field `G_INCLUDEAESGCM` reader - G_INCLUDEAESGCM"]
pub type GIncludeaesgcmR = crate::BitReader;
#[doc = "Field `G_INCLUDEAESXTS` reader - G_INCLUDEAESXTS"]
pub type GIncludeaesxtsR = crate::BitReader;
#[doc = "Field `G_INCLUDEDES` reader - G_INCLUDEDES"]
pub type GIncludedesR = crate::BitReader;
#[doc = "Field `G_INCLUDEHASH` reader - G_INCLUDEHASH"]
pub type GIncludehashR = crate::BitReader;
#[doc = "Field `G_INCLUDECHACHAPOLY` reader - G_INCLUDECHACHAPOLY"]
pub type GIncludechachapolyR = crate::BitReader;
#[doc = "Field `G_INCLUDESHA3` reader - G_INCLUDESHA3"]
pub type GIncludesha3R = crate::BitReader;
#[doc = "Field `G_INCLUDEZUC` reader - G_INCLUDEZUC"]
pub type GIncludezucR = crate::BitReader;
#[doc = "Field `G_INCLUDESM4` reader - G_INCLUDESM4"]
pub type GIncludesm4R = crate::BitReader;
#[doc = "Field `G_INCLUDEPKE` reader - G_INCLUDEPKE"]
pub type GIncludepkeR = crate::BitReader;
#[doc = "Field `G_INCLUDENDRNG` reader - G_INCLUDENDRNG"]
pub type GIncludendrngR = crate::BitReader;
#[doc = "Field `G_INCLUDEHPCHACHAPOLY` reader - G_INCLUDEHPCHACHAPOLY"]
pub type GIncludehpchachapolyR = crate::BitReader;
#[doc = "Field `G_INCLUDESNOW3G` reader - G_INCLUDESNOW3G"]
pub type GIncludesnow3gR = crate::BitReader;
#[doc = "Field `G_INCLUDEKASUMI` reader - G_INCLUDEKASUMI"]
pub type GIncludekasumiR = crate::BitReader;
impl R {
    #[doc = "Bit 0 - G_INCLUDEAES"]
    #[inline(always)]
    pub fn g_includeaes(&self) -> GIncludeaesR {
        GIncludeaesR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - G_INCLUDEAESGCM"]
    #[inline(always)]
    pub fn g_includeaesgcm(&self) -> GIncludeaesgcmR {
        GIncludeaesgcmR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - G_INCLUDEAESXTS"]
    #[inline(always)]
    pub fn g_includeaesxts(&self) -> GIncludeaesxtsR {
        GIncludeaesxtsR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - G_INCLUDEDES"]
    #[inline(always)]
    pub fn g_includedes(&self) -> GIncludedesR {
        GIncludedesR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - G_INCLUDEHASH"]
    #[inline(always)]
    pub fn g_includehash(&self) -> GIncludehashR {
        GIncludehashR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - G_INCLUDECHACHAPOLY"]
    #[inline(always)]
    pub fn g_includechachapoly(&self) -> GIncludechachapolyR {
        GIncludechachapolyR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - G_INCLUDESHA3"]
    #[inline(always)]
    pub fn g_includesha3(&self) -> GIncludesha3R {
        GIncludesha3R::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - G_INCLUDEZUC"]
    #[inline(always)]
    pub fn g_includezuc(&self) -> GIncludezucR {
        GIncludezucR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - G_INCLUDESM4"]
    #[inline(always)]
    pub fn g_includesm4(&self) -> GIncludesm4R {
        GIncludesm4R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - G_INCLUDEPKE"]
    #[inline(always)]
    pub fn g_includepke(&self) -> GIncludepkeR {
        GIncludepkeR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - G_INCLUDENDRNG"]
    #[inline(always)]
    pub fn g_includendrng(&self) -> GIncludendrngR {
        GIncludendrngR::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - G_INCLUDEHPCHACHAPOLY"]
    #[inline(always)]
    pub fn g_includehpchachapoly(&self) -> GIncludehpchachapolyR {
        GIncludehpchachapolyR::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - G_INCLUDESNOW3G"]
    #[inline(always)]
    pub fn g_includesnow3g(&self) -> GIncludesnow3gR {
        GIncludesnow3gR::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - G_INCLUDEKASUMI"]
    #[inline(always)]
    pub fn g_includekasumi(&self) -> GIncludekasumiR {
        GIncludekasumiR::new(((self.bits >> 13) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("INCLIPS_HWCFG")
            .field("g_includeaes", &self.g_includeaes())
            .field("g_includeaesgcm", &self.g_includeaesgcm())
            .field("g_includeaesxts", &self.g_includeaesxts())
            .field("g_includedes", &self.g_includedes())
            .field("g_includehash", &self.g_includehash())
            .field("g_includechachapoly", &self.g_includechachapoly())
            .field("g_includesha3", &self.g_includesha3())
            .field("g_includezuc", &self.g_includezuc())
            .field("g_includesm4", &self.g_includesm4())
            .field("g_includepke", &self.g_includepke())
            .field("g_includendrng", &self.g_includendrng())
            .field("g_includehpchachapoly", &self.g_includehpchachapoly())
            .field("g_includesnow3g", &self.g_includesnow3g())
            .field("g_includekasumi", &self.g_includekasumi())
            .finish()
    }
}
#[doc = "\n\nYou can [`read`](crate::Reg::read) this register and get [`inclips_hwcfg::R`](R). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct InclipsHwcfgSpec;
impl crate::RegisterSpec for InclipsHwcfgSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`inclips_hwcfg::R`](R) reader structure"]
impl crate::Readable for InclipsHwcfgSpec {}
#[doc = "`reset()` method sets INCLIPS_HWCFG to value 0x0611"]
impl crate::Resettable for InclipsHwcfgSpec {
    const RESET_VALUE: u32 = 0x0611;
}
