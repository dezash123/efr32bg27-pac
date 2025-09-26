#[doc = "Register `BSTCTRL` reader"]
pub type R = crate::R<BstctrlSpec>;
#[doc = "Register `BSTCTRL` writer"]
pub type W = crate::W<BstctrlSpec>;
#[doc = "Toff_max timeout control\n\nValue on reset: 7"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Bsttoffmax {
    #[doc = "0: Toff_max disabled"]
    Off = 0,
    #[doc = "1: 0.35us"]
    Tmax0p35us = 1,
    #[doc = "2: 0.63us"]
    Tmax0p63us = 2,
    #[doc = "3: 0.91us"]
    Tmax0p91us = 3,
    #[doc = "4: 1.19us"]
    Tmax1p19us = 4,
    #[doc = "5: 1.47us"]
    Tmax1p47us = 5,
    #[doc = "6: 1.75us"]
    Tmax1p75us = 6,
    #[doc = "7: 2.03us"]
    Tmax2p03us = 7,
}
impl From<Bsttoffmax> for u8 {
    #[inline(always)]
    fn from(variant: Bsttoffmax) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Bsttoffmax {
    type Ux = u8;
}
impl crate::IsEnum for Bsttoffmax {}
#[doc = "Field `BSTTOFFMAX` reader - Toff_max timeout control"]
pub type BsttoffmaxR = crate::FieldReader<Bsttoffmax>;
impl BsttoffmaxR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Bsttoffmax {
        match self.bits {
            0 => Bsttoffmax::Off,
            1 => Bsttoffmax::Tmax0p35us,
            2 => Bsttoffmax::Tmax0p63us,
            3 => Bsttoffmax::Tmax0p91us,
            4 => Bsttoffmax::Tmax1p19us,
            5 => Bsttoffmax::Tmax1p47us,
            6 => Bsttoffmax::Tmax1p75us,
            7 => Bsttoffmax::Tmax2p03us,
            _ => unreachable!(),
        }
    }
    #[doc = "Toff_max disabled"]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Bsttoffmax::Off
    }
    #[doc = "0.35us"]
    #[inline(always)]
    pub fn is_tmax_0p35us(&self) -> bool {
        *self == Bsttoffmax::Tmax0p35us
    }
    #[doc = "0.63us"]
    #[inline(always)]
    pub fn is_tmax_0p63us(&self) -> bool {
        *self == Bsttoffmax::Tmax0p63us
    }
    #[doc = "0.91us"]
    #[inline(always)]
    pub fn is_tmax_0p91us(&self) -> bool {
        *self == Bsttoffmax::Tmax0p91us
    }
    #[doc = "1.19us"]
    #[inline(always)]
    pub fn is_tmax_1p19us(&self) -> bool {
        *self == Bsttoffmax::Tmax1p19us
    }
    #[doc = "1.47us"]
    #[inline(always)]
    pub fn is_tmax_1p47us(&self) -> bool {
        *self == Bsttoffmax::Tmax1p47us
    }
    #[doc = "1.75us"]
    #[inline(always)]
    pub fn is_tmax_1p75us(&self) -> bool {
        *self == Bsttoffmax::Tmax1p75us
    }
    #[doc = "2.03us"]
    #[inline(always)]
    pub fn is_tmax_2p03us(&self) -> bool {
        *self == Bsttoffmax::Tmax2p03us
    }
}
#[doc = "Field `BSTTOFFMAX` writer - Toff_max timeout control"]
pub type BsttoffmaxW<'a, REG> = crate::FieldWriter<'a, REG, 3, Bsttoffmax, crate::Safe>;
impl<'a, REG> BsttoffmaxW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Toff_max disabled"]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Off)
    }
    #[doc = "0.35us"]
    #[inline(always)]
    pub fn tmax_0p35us(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Tmax0p35us)
    }
    #[doc = "0.63us"]
    #[inline(always)]
    pub fn tmax_0p63us(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Tmax0p63us)
    }
    #[doc = "0.91us"]
    #[inline(always)]
    pub fn tmax_0p91us(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Tmax0p91us)
    }
    #[doc = "1.19us"]
    #[inline(always)]
    pub fn tmax_1p19us(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Tmax1p19us)
    }
    #[doc = "1.47us"]
    #[inline(always)]
    pub fn tmax_1p47us(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Tmax1p47us)
    }
    #[doc = "1.75us"]
    #[inline(always)]
    pub fn tmax_1p75us(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Tmax1p75us)
    }
    #[doc = "2.03us"]
    #[inline(always)]
    pub fn tmax_2p03us(self) -> &'a mut crate::W<REG> {
        self.variant(Bsttoffmax::Tmax2p03us)
    }
}
#[doc = "Ton_max timeout control\n\nValue on reset: 4"]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Ipktmaxctrl {
    #[doc = "0: Ton_max disabled"]
    Off = 0,
    #[doc = "1: 0.35us"]
    Tmax0p35us = 1,
    #[doc = "2: 0.63us"]
    Tmax0p63us = 2,
    #[doc = "3: 0.91us"]
    Tmax0p91us = 3,
    #[doc = "4: 1.19us"]
    Tmax1p19us = 4,
    #[doc = "5: 1.47us"]
    Tmax1p47us = 5,
    #[doc = "6: 1.75us"]
    Tmax1p75us = 6,
    #[doc = "7: 2.03us"]
    Tmax2p03us = 7,
}
impl From<Ipktmaxctrl> for u8 {
    #[inline(always)]
    fn from(variant: Ipktmaxctrl) -> Self {
        variant as _
    }
}
impl crate::FieldSpec for Ipktmaxctrl {
    type Ux = u8;
}
impl crate::IsEnum for Ipktmaxctrl {}
#[doc = "Field `IPKTMAXCTRL` reader - Ton_max timeout control"]
pub type IpktmaxctrlR = crate::FieldReader<Ipktmaxctrl>;
impl IpktmaxctrlR {
    #[doc = "Get enumerated values variant"]
    #[inline(always)]
    pub const fn variant(&self) -> Ipktmaxctrl {
        match self.bits {
            0 => Ipktmaxctrl::Off,
            1 => Ipktmaxctrl::Tmax0p35us,
            2 => Ipktmaxctrl::Tmax0p63us,
            3 => Ipktmaxctrl::Tmax0p91us,
            4 => Ipktmaxctrl::Tmax1p19us,
            5 => Ipktmaxctrl::Tmax1p47us,
            6 => Ipktmaxctrl::Tmax1p75us,
            7 => Ipktmaxctrl::Tmax2p03us,
            _ => unreachable!(),
        }
    }
    #[doc = "Ton_max disabled"]
    #[inline(always)]
    pub fn is_off(&self) -> bool {
        *self == Ipktmaxctrl::Off
    }
    #[doc = "0.35us"]
    #[inline(always)]
    pub fn is_tmax_0p35us(&self) -> bool {
        *self == Ipktmaxctrl::Tmax0p35us
    }
    #[doc = "0.63us"]
    #[inline(always)]
    pub fn is_tmax_0p63us(&self) -> bool {
        *self == Ipktmaxctrl::Tmax0p63us
    }
    #[doc = "0.91us"]
    #[inline(always)]
    pub fn is_tmax_0p91us(&self) -> bool {
        *self == Ipktmaxctrl::Tmax0p91us
    }
    #[doc = "1.19us"]
    #[inline(always)]
    pub fn is_tmax_1p19us(&self) -> bool {
        *self == Ipktmaxctrl::Tmax1p19us
    }
    #[doc = "1.47us"]
    #[inline(always)]
    pub fn is_tmax_1p47us(&self) -> bool {
        *self == Ipktmaxctrl::Tmax1p47us
    }
    #[doc = "1.75us"]
    #[inline(always)]
    pub fn is_tmax_1p75us(&self) -> bool {
        *self == Ipktmaxctrl::Tmax1p75us
    }
    #[doc = "2.03us"]
    #[inline(always)]
    pub fn is_tmax_2p03us(&self) -> bool {
        *self == Ipktmaxctrl::Tmax2p03us
    }
}
#[doc = "Field `IPKTMAXCTRL` writer - Ton_max timeout control"]
pub type IpktmaxctrlW<'a, REG> = crate::FieldWriter<'a, REG, 3, Ipktmaxctrl, crate::Safe>;
impl<'a, REG> IpktmaxctrlW<'a, REG>
where
    REG: crate::Writable + crate::RegisterSpec,
    REG::Ux: From<u8>,
{
    #[doc = "Ton_max disabled"]
    #[inline(always)]
    pub fn off(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Off)
    }
    #[doc = "0.35us"]
    #[inline(always)]
    pub fn tmax_0p35us(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Tmax0p35us)
    }
    #[doc = "0.63us"]
    #[inline(always)]
    pub fn tmax_0p63us(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Tmax0p63us)
    }
    #[doc = "0.91us"]
    #[inline(always)]
    pub fn tmax_0p91us(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Tmax0p91us)
    }
    #[doc = "1.19us"]
    #[inline(always)]
    pub fn tmax_1p19us(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Tmax1p19us)
    }
    #[doc = "1.47us"]
    #[inline(always)]
    pub fn tmax_1p47us(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Tmax1p47us)
    }
    #[doc = "1.75us"]
    #[inline(always)]
    pub fn tmax_1p75us(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Tmax1p75us)
    }
    #[doc = "2.03us"]
    #[inline(always)]
    pub fn tmax_2p03us(self) -> &'a mut crate::W<REG> {
        self.variant(Ipktmaxctrl::Tmax2p03us)
    }
}
impl R {
    #[doc = "Bits 0:2 - Toff_max timeout control"]
    #[inline(always)]
    pub fn bsttoffmax(&self) -> BsttoffmaxR {
        BsttoffmaxR::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 4:6 - Ton_max timeout control"]
    #[inline(always)]
    pub fn ipktmaxctrl(&self) -> IpktmaxctrlR {
        IpktmaxctrlR::new(((self.bits >> 4) & 7) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("BSTCTRL")
            .field("bsttoffmax", &self.bsttoffmax())
            .field("ipktmaxctrl", &self.ipktmaxctrl())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:2 - Toff_max timeout control"]
    #[inline(always)]
    pub fn bsttoffmax(&mut self) -> BsttoffmaxW<'_, BstctrlSpec> {
        BsttoffmaxW::new(self, 0)
    }
    #[doc = "Bits 4:6 - Ton_max timeout control"]
    #[inline(always)]
    pub fn ipktmaxctrl(&mut self) -> IpktmaxctrlW<'_, BstctrlSpec> {
        IpktmaxctrlW::new(self, 4)
    }
}
#[doc = "Boost Control Register\n\nYou can [`read`](crate::Reg::read) this register and get [`bstctrl::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`bstctrl::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct BstctrlSpec;
impl crate::RegisterSpec for BstctrlSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`bstctrl::R`](R) reader structure"]
impl crate::Readable for BstctrlSpec {}
#[doc = "`write(|w| ..)` method takes [`bstctrl::W`](W) writer structure"]
impl crate::Writable for BstctrlSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets BSTCTRL to value 0x47"]
impl crate::Resettable for BstctrlSpec {
    const RESET_VALUE: u32 = 0x47;
}
