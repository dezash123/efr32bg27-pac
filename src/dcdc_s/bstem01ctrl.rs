#[doc = "Register `BSTEM01CTRL` reader"]
pub type R = crate::R<Bstem01ctrlSpec>;
#[doc = "Register `BSTEM01CTRL` writer"]
pub type W = crate::W<Bstem01ctrlSpec>;
#[doc = "EM01 Peak Current Setting\n\nValue on reset: 13"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipkval {
    #[doc = "4: Ipeak = 90mA, Iload = 10 mA"]
    Load10mA = 4,
    #[doc = "5: Ipeak = 100mA, Iload = 11.7 mA"]
    Load11mA = 5,
    #[doc = "6: Ipeak = 110mA, Iload = 13.3 mA"]
    Load13mA = 6,
    #[doc = "7: Ipeak = 120mA, Iload = 15 mA"]
    Load15mA = 7,
    #[doc = "8: Ipeak = 130mA, Iload = 16.7 mA"]
    Load16mA = 8,
    #[doc = "9: Ipeak = 140mA, Iload = 18.3 mA"]
    Load18mA = 9,
    #[doc = "10: Ipeak = 150mA, Iload = 20 mA"]
    Load20mA = 10,
    #[doc = "11: Ipeak = 160mA, Iload = 21.7 mA"]
    Load21mA = 11,
    #[doc = "12: Ipeak = 170mA, Iload = 23.3 mA"]
    Load23mA = 12,
    #[doc = "13: Ipeak = 180mA, Iload = 25 mA"]
    Load25mA = 13,
    #[doc = "14: Ipeak = 190mA, Iload = 26.7 mA"]
    Load26mA = 14,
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
#[doc = "Field `IPKVAL` reader - EM01 Peak Current Setting"]
pub type IpkvalR = crate::FieldReader<Ipkval>;
impl IpkvalR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Option<Ipkval> {
        match self.bits {
            4 => Some(Ipkval::Load10mA),
            5 => Some(Ipkval::Load11mA),
            6 => Some(Ipkval::Load13mA),
            7 => Some(Ipkval::Load15mA),
            8 => Some(Ipkval::Load16mA),
            9 => Some(Ipkval::Load18mA),
            10 => Some(Ipkval::Load20mA),
            11 => Some(Ipkval::Load21mA),
            12 => Some(Ipkval::Load23mA),
            13 => Some(Ipkval::Load25mA),
            14 => Some(Ipkval::Load26mA),
            _ => None,
        }
    }
    #[doc = "Ipeak = 90mA, Iload = 10 mA"]
    #[inline(always)]
    pub fn is_load10m_a(&self) -> bool {
        *self == Ipkval::Load10mA
    }
    #[doc = "Ipeak = 100mA, Iload = 11.7 mA"]
    #[inline(always)]
    pub fn is_load11m_a(&self) -> bool {
        *self == Ipkval::Load11mA
    }
    #[doc = "Ipeak = 110mA, Iload = 13.3 mA"]
    #[inline(always)]
    pub fn is_load13m_a(&self) -> bool {
        *self == Ipkval::Load13mA
    }
    #[doc = "Ipeak = 120mA, Iload = 15 mA"]
    #[inline(always)]
    pub fn is_load15m_a(&self) -> bool {
        *self == Ipkval::Load15mA
    }
    #[doc = "Ipeak = 130mA, Iload = 16.7 mA"]
    #[inline(always)]
    pub fn is_load16m_a(&self) -> bool {
        *self == Ipkval::Load16mA
    }
    #[doc = "Ipeak = 140mA, Iload = 18.3 mA"]
    #[inline(always)]
    pub fn is_load18m_a(&self) -> bool {
        *self == Ipkval::Load18mA
    }
    #[doc = "Ipeak = 150mA, Iload = 20 mA"]
    #[inline(always)]
    pub fn is_load20m_a(&self) -> bool {
        *self == Ipkval::Load20mA
    }
    #[doc = "Ipeak = 160mA, Iload = 21.7 mA"]
    #[inline(always)]
    pub fn is_load21m_a(&self) -> bool {
        *self == Ipkval::Load21mA
    }
    #[doc = "Ipeak = 170mA, Iload = 23.3 mA"]
    #[inline(always)]
    pub fn is_load23m_a(&self) -> bool {
        *self == Ipkval::Load23mA
    }
    #[doc = "Ipeak = 180mA, Iload = 25 mA"]
    #[inline(always)]
    pub fn is_load25m_a(&self) -> bool {
        *self == Ipkval::Load25mA
    }
    #[doc = "Ipeak = 190mA, Iload = 26.7 mA"]
    #[inline(always)]
    pub fn is_load26m_a(&self) -> bool {
        *self == Ipkval::Load26mA
    }
}
#[doc = "Field `IPKVAL` writer - EM01 Peak Current Setting"]
pub type IpkvalW<'a, REG> = crate::FieldWriter<'a, REG, 4, Ipkval>;
impl<'a, REG> IpkvalW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Ipeak = 90mA, Iload = 10 mA"]
    #[inline(always)]
    pub fn load10m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load10mA)
    }
    #[doc = "Ipeak = 100mA, Iload = 11.7 mA"]
    #[inline(always)]
    pub fn load11m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load11mA)
    }
    #[doc = "Ipeak = 110mA, Iload = 13.3 mA"]
    #[inline(always)]
    pub fn load13m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load13mA)
    }
    #[doc = "Ipeak = 120mA, Iload = 15 mA"]
    #[inline(always)]
    pub fn load15m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load15mA)
    }
    #[doc = "Ipeak = 130mA, Iload = 16.7 mA"]
    #[inline(always)]
    pub fn load16m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load16mA)
    }
    #[doc = "Ipeak = 140mA, Iload = 18.3 mA"]
    #[inline(always)]
    pub fn load18m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load18mA)
    }
    #[doc = "Ipeak = 150mA, Iload = 20 mA"]
    #[inline(always)]
    pub fn load20m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load20mA)
    }
    #[doc = "Ipeak = 160mA, Iload = 21.7 mA"]
    #[inline(always)]
    pub fn load21m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load21mA)
    }
    #[doc = "Ipeak = 170mA, Iload = 23.3 mA"]
    #[inline(always)]
    pub fn load23m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load23mA)
    }
    #[doc = "Ipeak = 180mA, Iload = 25 mA"]
    #[inline(always)]
    pub fn load25m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load25mA)
    }
    #[doc = "Ipeak = 190mA, Iload = 26.7 mA"]
    #[inline(always)]
    pub fn load26m_a(self) -> &'a mut crate::W<REG> {
        self.variant(Ipkval::Load26mA)
    }
}
#[doc = "EM01 Drive Speed Setting\n\nValue on reset: 1"]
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
#[doc = "Field `DRVSPEED` reader - EM01 Drive Speed Setting"]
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
#[doc = "Field `DRVSPEED` writer - EM01 Drive Speed Setting"]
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
    #[doc = "Bits 0:3 - EM01 Peak Current Setting"]
    #[inline(always)]
    pub fn ipkval(&self) -> IpkvalR {
        IpkvalR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 8:9 - EM01 Drive Speed Setting"]
    #[inline(always)]
    pub fn drvspeed(&self) -> DrvspeedR {
        DrvspeedR::new(((self.bits >> 8) & 3) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BSTEM01CTRL")
            .field("ipkval", &self.ipkval())
            .field("drvspeed", &self.drvspeed())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:3 - EM01 Peak Current Setting"]
    #[inline(always)]
    pub fn ipkval(&mut self) -> IpkvalW<'_, Bstem01ctrlSpec> {
        IpkvalW::new(self, 0)
    }
    #[doc = "Bits 8:9 - EM01 Drive Speed Setting"]
    #[inline(always)]
    pub fn drvspeed(&mut self) -> DrvspeedW<'_, Bstem01ctrlSpec> {
        DrvspeedW::new(self, 8)
    }
}
#[doc = "Boost cfg EM01 ctrl\n\nYou can [`read`](crate::Reg::read) this register and get [`bstem01ctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bstem01ctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Bstem01ctrlSpec;
impl crate::RegisterSpec for Bstem01ctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bstem01ctrl::R`](R) reader structure"]
impl crate::Readable for Bstem01ctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`bstem01ctrl::W`](W) writer structure"]
impl crate::Writable for Bstem01ctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BSTEM01CTRL to value 0x010d"]
impl crate::Resettable for Bstem01ctrlSpec {
    const RESET_VALUE: u32 = 0x010d;
}
