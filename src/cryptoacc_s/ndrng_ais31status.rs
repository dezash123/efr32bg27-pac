#[doc = "Register `NDRNG_AIS31STATUS` reader"]
pub type R = crate::R<NdrngAis31statusSpec>;
#[doc = "Register `NDRNG_AIS31STATUS` writer"]
pub type W = crate::W<NdrngAis31statusSpec>;
#[doc = "Field `NUMPRELIMALARMS` reader - NUMPRELIMALARMS"]
pub type NumprelimalarmsR = crate::FieldReader<u16>;
#[doc = "Field `NUMPRELIMALARMS` writer - NUMPRELIMALARMS"]
pub type NumprelimalarmsW<'a, REG> = crate::FieldWriter<'a, REG, 16, u16>;
#[doc = "Field `PRELIMNOISEALARMRNG` reader - PRELIMNOISEALARMRNG"]
pub type PrelimnoisealarmrngR = crate::BitReader;
#[doc = "Field `PRELIMNOISEALARMRNG` writer - PRELIMNOISEALARMRNG"]
pub type PrelimnoisealarmrngW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PRELIMNOISEALARMREP` reader - PRELIMNOISEALARMREP"]
pub type PrelimnoisealarmrepR = crate::BitReader;
#[doc = "Field `PRELIMNOISEALARMREP` writer - PRELIMNOISEALARMREP"]
pub type PrelimnoisealarmrepW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:15 - NUMPRELIMALARMS"]
    #[inline(always)]
    pub fn numprelimalarms(&self) -> NumprelimalarmsR {
        NumprelimalarmsR::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bit 16 - PRELIMNOISEALARMRNG"]
    #[inline(always)]
    pub fn prelimnoisealarmrng(&self) -> PrelimnoisealarmrngR {
        PrelimnoisealarmrngR::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - PRELIMNOISEALARMREP"]
    #[inline(always)]
    pub fn prelimnoisealarmrep(&self) -> PrelimnoisealarmrepR {
        PrelimnoisealarmrepR::new(((self.bits >> 17) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("NDRNG_AIS31STATUS")
            .field("numprelimalarms", &self.numprelimalarms())
            .field("prelimnoisealarmrng", &self.prelimnoisealarmrng())
            .field("prelimnoisealarmrep", &self.prelimnoisealarmrep())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:15 - NUMPRELIMALARMS"]
    #[inline(always)]
    pub fn numprelimalarms(&mut self) -> NumprelimalarmsW<'_, NdrngAis31statusSpec> {
        NumprelimalarmsW::new(self, 0)
    }
    #[doc = "Bit 16 - PRELIMNOISEALARMRNG"]
    #[inline(always)]
    pub fn prelimnoisealarmrng(&mut self) -> PrelimnoisealarmrngW<'_, NdrngAis31statusSpec> {
        PrelimnoisealarmrngW::new(self, 16)
    }
    #[doc = "Bit 17 - PRELIMNOISEALARMREP"]
    #[inline(always)]
    pub fn prelimnoisealarmrep(&mut self) -> PrelimnoisealarmrepW<'_, NdrngAis31statusSpec> {
        PrelimnoisealarmrepW::new(self, 17)
    }
}
#[doc = "AIS31 status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31status::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31status::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct NdrngAis31statusSpec;
impl crate::RegisterSpec for NdrngAis31statusSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ndrng_ais31status::R`](R) reader structure"]
impl crate::Readable for NdrngAis31statusSpec {}
#[doc = "`write(|w| ..)` method takes [`ndrng_ais31status::W`](W) writer structure"]
impl crate::Writable for NdrngAis31statusSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets NDRNG_AIS31STATUS to value 0"]
impl crate::Resettable for NdrngAis31statusSpec {}
