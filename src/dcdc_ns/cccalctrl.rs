#[doc = "Register `CCCALCTRL` reader"]
pub type R = crate::R<CccalctrlSpec>;
#[doc = "Register `CCCALCTRL` writer"]
pub type W = crate::W<CccalctrlSpec>;
#[doc = "Field `CCLOADEN` reader - CC Load Circuit Enable"]
pub type CcloadenR = crate::BitReader;
#[doc = "Field `CCLOADEN` writer - CC Load Circuit Enable"]
pub type CcloadenW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Load Current Level\n\nValue on reset: 0"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Cclvl {
    #[doc = "0: Nominal 0.25mA"]
    Load0 = 0,
    #[doc = "1: Nominal 0.50mA"]
    Load1 = 1,
    #[doc = "2: Nominal 1.00mA"]
    Load2 = 2,
    #[doc = "3: Nominal 1.50mA"]
    Load3 = 3,
    #[doc = "4: Nominal 2.00mA"]
    Load4 = 4,
    #[doc = "5: Nominal 4.00mA"]
    Load5 = 5,
    #[doc = "6: Nominal 6.00mA"]
    Load6 = 6,
    #[doc = "7: Nominal 8.00mA"]
    Load7 = 7,
}
impl From<Cclvl> for u8 {
    #[inline(always)]
    fn from(variant: Cclvl) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Cclvl {
    type Ux = u8;
}
impl crate::IsEnum for Cclvl {}
#[doc = "Field `CCLVL` reader - Load Current Level"]
pub type CclvlR = crate::FieldReader<Cclvl>;
impl CclvlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Cclvl {
        match self.bits {
            0 => Cclvl::Load0,
            1 => Cclvl::Load1,
            2 => Cclvl::Load2,
            3 => Cclvl::Load3,
            4 => Cclvl::Load4,
            5 => Cclvl::Load5,
            6 => Cclvl::Load6,
            7 => Cclvl::Load7,
            _ => unreachable!(),
        }
    }
    #[doc = "Nominal 0.25mA"]
    #[inline(always)]
    pub fn is_load0(&self) -> bool {
        *self == Cclvl::Load0
    }
    #[doc = "Nominal 0.50mA"]
    #[inline(always)]
    pub fn is_load1(&self) -> bool {
        *self == Cclvl::Load1
    }
    #[doc = "Nominal 1.00mA"]
    #[inline(always)]
    pub fn is_load2(&self) -> bool {
        *self == Cclvl::Load2
    }
    #[doc = "Nominal 1.50mA"]
    #[inline(always)]
    pub fn is_load3(&self) -> bool {
        *self == Cclvl::Load3
    }
    #[doc = "Nominal 2.00mA"]
    #[inline(always)]
    pub fn is_load4(&self) -> bool {
        *self == Cclvl::Load4
    }
    #[doc = "Nominal 4.00mA"]
    #[inline(always)]
    pub fn is_load5(&self) -> bool {
        *self == Cclvl::Load5
    }
    #[doc = "Nominal 6.00mA"]
    #[inline(always)]
    pub fn is_load6(&self) -> bool {
        *self == Cclvl::Load6
    }
    #[doc = "Nominal 8.00mA"]
    #[inline(always)]
    pub fn is_load7(&self) -> bool {
        *self == Cclvl::Load7
    }
}
#[doc = "Field `CCLVL` writer - Load Current Level"]
pub type CclvlW<'a, REG> = crate::FieldWriter<'a, REG, 3, Cclvl, crate::Safe>;
impl<'a, REG> CclvlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Nominal 0.25mA"]
    #[inline(always)]
    pub fn load0(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load0)
    }
    #[doc = "Nominal 0.50mA"]
    #[inline(always)]
    pub fn load1(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load1)
    }
    #[doc = "Nominal 1.00mA"]
    #[inline(always)]
    pub fn load2(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load2)
    }
    #[doc = "Nominal 1.50mA"]
    #[inline(always)]
    pub fn load3(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load3)
    }
    #[doc = "Nominal 2.00mA"]
    #[inline(always)]
    pub fn load4(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load4)
    }
    #[doc = "Nominal 4.00mA"]
    #[inline(always)]
    pub fn load5(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load5)
    }
    #[doc = "Nominal 6.00mA"]
    #[inline(always)]
    pub fn load6(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load6)
    }
    #[doc = "Nominal 8.00mA"]
    #[inline(always)]
    pub fn load7(self) -> &'a mut crate::W<REG> {
        self.variant(Cclvl::Load7)
    }
}
#[doc = "Field `CCCALEM2` reader - CC Calibrate EM2"]
pub type Cccalem2R = crate::BitReader;
#[doc = "Field `CCCALEM2` writer - CC Calibrate EM2"]
pub type Cccalem2W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CCCALHALT` reader - CC Calibration Halt Req"]
pub type CccalhaltR = crate::BitReader;
#[doc = "Field `CCCALHALT` writer - CC Calibration Halt Req"]
pub type CccalhaltW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - CC Load Circuit Enable"]
    #[inline(always)]
    pub fn ccloaden(&self) -> CcloadenR {
        CcloadenR::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:3 - Load Current Level"]
    #[inline(always)]
    pub fn cclvl(&self) -> CclvlR {
        CclvlR::new(((self.bits >> 1) & 7) as u8)
    }
    #[doc = "Bit 8 - CC Calibrate EM2"]
    #[inline(always)]
    pub fn cccalem2(&self) -> Cccalem2R {
        Cccalem2R::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - CC Calibration Halt Req"]
    #[inline(always)]
    pub fn cccalhalt(&self) -> CccalhaltR {
        CccalhaltR::new(((self.bits >> 9) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("CCCALCTRL")
            .field("ccloaden", &self.ccloaden())
            .field("cclvl", &self.cclvl())
            .field("cccalem2", &self.cccalem2())
            .field("cccalhalt", &self.cccalhalt())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - CC Load Circuit Enable"]
    #[inline(always)]
    pub fn ccloaden(&mut self) -> CcloadenW<'_, CccalctrlSpec> {
        CcloadenW::new(self, 0)
    }
    #[doc = "Bits 1:3 - Load Current Level"]
    #[inline(always)]
    pub fn cclvl(&mut self) -> CclvlW<'_, CccalctrlSpec> {
        CclvlW::new(self, 1)
    }
    #[doc = "Bit 8 - CC Calibrate EM2"]
    #[inline(always)]
    pub fn cccalem2(&mut self) -> Cccalem2W<'_, CccalctrlSpec> {
        Cccalem2W::new(self, 8)
    }
    #[doc = "Bit 9 - CC Calibration Halt Req"]
    #[inline(always)]
    pub fn cccalhalt(&mut self) -> CccalhaltW<'_, CccalctrlSpec> {
        CccalhaltW::new(self, 9)
    }
}
#[doc = "Coulomb Counter Calibration Control\n\nYou can [`read`](crate::Reg::read) this register and get [`cccalctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`cccalctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct CccalctrlSpec;
impl crate::RegisterSpec for CccalctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`cccalctrl::R`](R) reader structure"]
impl crate::Readable for CccalctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`cccalctrl::W`](W) writer structure"]
impl crate::Writable for CccalctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets CCCALCTRL to value 0"]
impl crate::Resettable for CccalctrlSpec {}
