#[doc = "Register `EUSART0CLKCTRL` reader"]
pub type R = crate::R<Eusart0clkctrlSpec>;
#[doc = "Register `EUSART0CLKCTRL` writer"]
pub type W = crate::W<Eusart0clkctrlSpec>;
#[doc = "Clock Select\n\nValue on reset: 1"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Clksel {
    #[doc = "0: UART is not clocked"]
    Disabled = 0,
    #[doc = "1: EM01GRPACLK is clocking EUSART0"]
    Em01grpaclk = 1,
    #[doc = "2: EM23GRPACLK is clocking EUSART0"]
    Em23grpaclk = 2,
    #[doc = "3: FSRCO is clocking EUSART0"]
    Fsrco = 3,
}
impl From<Clksel> for u8 {
    #[inline(always)]
    fn from(variant: Clksel) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Clksel {
    type Ux = u8;
}
impl crate::IsEnum for Clksel {}
#[doc = "Field `CLKSEL` reader - Clock Select"]
pub type ClkselR = crate::FieldReader<Clksel>;
impl ClkselR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Clksel {
        match self.bits {
            0 => Clksel::Disabled,
            1 => Clksel::Em01grpaclk,
            2 => Clksel::Em23grpaclk,
            3 => Clksel::Fsrco,
            _ => unreachable!(),
        }
    }
    #[doc = "UART is not clocked"]
    #[inline(always)]
    pub fn is_disabled(&self) -> bool {
        *self == Clksel::Disabled
    }
    #[doc = "EM01GRPACLK is clocking EUSART0"]
    #[inline(always)]
    pub fn is_em01grpaclk(&self) -> bool {
        *self == Clksel::Em01grpaclk
    }
    #[doc = "EM23GRPACLK is clocking EUSART0"]
    #[inline(always)]
    pub fn is_em23grpaclk(&self) -> bool {
        *self == Clksel::Em23grpaclk
    }
    #[doc = "FSRCO is clocking EUSART0"]
    #[inline(always)]
    pub fn is_fsrco(&self) -> bool {
        *self == Clksel::Fsrco
    }
}
#[doc = "Field `CLKSEL` writer - Clock Select"]
pub type ClkselW<'a, REG> = crate::FieldWriter<'a, REG, 2, Clksel, crate::Safe>;
impl<'a, REG> ClkselW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "UART is not clocked"]
    #[inline(always)]
    pub fn disabled(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Disabled)
    }
    #[doc = "EM01GRPACLK is clocking EUSART0"]
    #[inline(always)]
    pub fn em01grpaclk(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Em01grpaclk)
    }
    #[doc = "EM23GRPACLK is clocking EUSART0"]
    #[inline(always)]
    pub fn em23grpaclk(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Em23grpaclk)
    }
    #[doc = "FSRCO is clocking EUSART0"]
    #[inline(always)]
    pub fn fsrco(self) -> &'a mut crate::W<REG> {
        self.variant(Clksel::Fsrco)
    }
}
impl R {
    #[doc = "Bits 0:1 - Clock Select"]
    #[inline(always)]
    pub fn clksel(&self) -> ClkselR {
        ClkselR::new((self.bits & 3) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("EUSART0CLKCTRL")
            .field("clksel", &self.clksel())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:1 - Clock Select"]
    #[inline(always)]
    pub fn clksel(&mut self) -> ClkselW<'_, Eusart0clkctrlSpec> {
        ClkselW::new(self, 0)
    }
}
#[doc = "No Description\n\nYou can [`read`](crate::Reg::read) this register and get [`eusart0clkctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`eusart0clkctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Eusart0clkctrlSpec;
impl crate::RegisterSpec for Eusart0clkctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`eusart0clkctrl::R`](R) reader structure"]
impl crate::Readable for Eusart0clkctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`eusart0clkctrl::W`](W) writer structure"]
impl crate::Writable for Eusart0clkctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets EUSART0CLKCTRL to value 0x01"]
impl crate::Resettable for Eusart0clkctrlSpec {
    const RESET_VALUE: u32 = 0x01;
}
