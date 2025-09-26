#[doc = "Register `BSTEM23CTRL` reader"]
pub type R = crate::R<Bstem23ctrlSpec>;
#[doc = "Register `BSTEM23CTRL` writer"]
pub type W = crate::W<Bstem23ctrlSpec>;
#[doc = "EM23 Peak Current Setting\n\nValue on reset: 10"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipkval {
    #[doc = "4: Ipeak = 90mA, Iload = 5 mA"]
    Load5mA = 4,
    #[doc = "10: Ipeak = 150mA, Iload = 10 mA"]
    Load10mA = 10,
}
impl From<Ipkval> for u8 {
    #[inline(always)]
    fn from(variant: Ipkval) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ipkval {
    type Ux = u8;
}
impl crate::IsEnum for Ipkval {}
#[doc = "Field `IPKVAL` reader - EM23 Peak Current Setting"]
pub type IpkvalR = crate::FieldReader<Ipkval>;
impl IpkvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ipkval> {
        match self.bits {
            4 => Some(Ipkval::Load5mA),
            10 => Some(Ipkval::Load10mA),
            _ => None,
        }
    }
    #[doc = "Ipeak = 90mA, Iload = 5 mA"]
    #[inline(always)]
    pub fn is_load5m_a(&self) -> bool {
        *self == Ipkval::Load5mA
    }
    #[doc = "Ipeak = 150mA, Iload = 10 mA"]
    #[inline(always)]
    pub fn is_load10m_a(&self) -> bool {
        *self == Ipkval::Load10mA
    }
}
#[doc = "Field `IPKVAL` writer - EM23 Peak Current Setting"]
pub type IpkvalW<'a, REG> = crate::FieldWriter<'a, REG, 4, Ipkval>;
impl<'a, REG> IpkvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Ipeak = 90mA, Iload = 5 mA"]
    #[inline(always)]
    pub fn load5m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load5mA)
    }
    #[doc = "Ipeak = 150mA, Iload = 10 mA"]
    #[inline(always)]
    pub fn load10m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load10mA)
    }
}
#[doc = "EM23 Drive Speed Setting\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Drvspeed {
    #[doc = "1: Recommended for use for best efficiency and low EMI"]
    DefaultSetting = 1,
}
impl From<Drvspeed> for u8 {
    #[inline(always)]
    fn from(variant: Drvspeed) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Drvspeed {
    type Ux = u8;
}
impl crate::IsEnum for Drvspeed {}
#[doc = "Field `DRVSPEED` reader - EM23 Drive Speed Setting"]
pub type DrvspeedR = crate::FieldReader<Drvspeed>;
impl DrvspeedR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Drvspeed> {
        match self.bits {
            1 => Some(Drvspeed::DefaultSetting),
            _ => None,
        }
    }
    #[doc = "Recommended for use for best efficiency and low EMI"]
    #[inline(always)]
    pub fn is_default_setting(&self) -> bool {
        *self == Drvspeed::DefaultSetting
    }
}
#[doc = "Field `DRVSPEED` writer - EM23 Drive Speed Setting"]
pub type DrvspeedW<'a, REG> = crate::FieldWriter<'a, REG, 2, Drvspeed>;
impl<'a, REG> DrvspeedW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Recommended for use for best efficiency and low EMI"]
    #[inline(always)]
    pub fn default_setting(self) -> &'a mut crate::W<REG> {
        self.variant(Drvspeed::DefaultSetting)
    }
}
impl R {
    #[doc = "Bits 0:3 - EM23 Peak Current Setting"]
    #[inline(always)]
    pub fn ipkval(&self) -> IpkvalR {
        IpkvalR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 8:9 - EM23 Drive Speed Setting"]
    #[inline(always)]
    pub fn drvspeed(&self) -> DrvspeedR {
        DrvspeedR::new(((self.bits >> 8) & 3) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BSTEM23CTRL")
            .field("ipkval", &self.ipkval())
            .field("drvspeed", &self.drvspeed())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:3 - EM23 Peak Current Setting"]
    #[inline(always)]
    pub fn ipkval(&mut self) -> IpkvalW<'_, Bstem23ctrlSpec> {
        IpkvalW::new(self, 0)
    }
    #[doc = "Bits 8:9 - EM23 Drive Speed Setting"]
    #[inline(always)]
    pub fn drvspeed(&mut self) -> DrvspeedW<'_, Bstem23ctrlSpec> {
        DrvspeedW::new(self, 8)
    }
}
#[doc = "Boost cfg EM23 ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`bstem23ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bstem23ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Bstem23ctrlSpec;
impl crate::RegisterSpec for Bstem23ctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bstem23ctrl::R`](R) reader structure"]
impl crate::Readable for Bstem23ctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`bstem23ctrl::W`](W) writer structure"]
impl crate::Writable for Bstem23ctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BSTEM23CTRL to value 0x010a"]
impl crate::Resettable for Bstem23ctrlSpec {
    const RESET_VALUE: u32 = 0x010a;
}
