#[doc = "Register `PPUSATD1` reader"]
pub type R = crate::R<Ppusatd1Spec>;
#[doc = "Register `PPUSATD1` writer"]
pub type W = crate::W<Ppusatd1Spec>;
#[doc = "Field `DCDC` reader - DCDC Secure Access"]
pub type DcdcR = crate::BitReader;
#[doc = "Field `DCDC` writer - DCDC Secure Access"]
pub type DcdcW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `PDM` reader - PDM Secure Access"]
pub type PdmR = crate::BitReader;
#[doc = "Field `PDM` writer - PDM Secure Access"]
pub type PdmW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RFSENSE` reader - RFSENSE Secure Access"]
pub type RfsenseR = crate::BitReader;
#[doc = "Field `RFSENSE` writer - RFSENSE Secure Access"]
pub type RfsenseW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SEPUF` reader - SEPUF Secure Access"]
pub type SepufR = crate::BitReader;
#[doc = "Field `SEPUF` writer - SEPUF Secure Access"]
pub type SepufW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ETAMPDET` reader - ETAMPDET Secure Access"]
pub type EtampdetR = crate::BitReader;
#[doc = "Field `ETAMPDET` writer - ETAMPDET Secure Access"]
pub type EtampdetW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RADIOAES` reader - RADIOAES Secure Access"]
pub type RadioaesR = crate::BitReader;
#[doc = "Field `RADIOAES` writer - RADIOAES Secure Access"]
pub type RadioaesW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SMU` reader - SMU Secure Access"]
pub type SmuR = crate::BitReader;
#[doc = "Field `SMU` writer - SMU Secure Access"]
pub type SmuW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SMUCFGNS` reader - SMUCFGNS Secure Access"]
pub type SmucfgnsR = crate::BitReader;
#[doc = "Field `SMUCFGNS` writer - SMUCFGNS Secure Access"]
pub type SmucfgnsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RTCC` reader - RTCC Secure Access"]
pub type RtccR = crate::BitReader;
#[doc = "Field `RTCC` writer - RTCC Secure Access"]
pub type RtccW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `LETIMER0` reader - LETIMER0 Secure Access"]
pub type Letimer0R = crate::BitReader;
#[doc = "Field `LETIMER0` writer - LETIMER0 Secure Access"]
pub type Letimer0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `IADC0` reader - IADC0 Secure Access"]
pub type Iadc0R = crate::BitReader;
#[doc = "Field `IADC0` writer - IADC0 Secure Access"]
pub type Iadc0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `ACMP0` reader - ACMP0 Secure Access"]
pub type Acmp0R = crate::BitReader;
#[doc = "Field `ACMP0` writer - ACMP0 Secure Access"]
pub type Acmp0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `I2C0` reader - I2C0 Secure Access"]
pub type I2c0R = crate::BitReader;
#[doc = "Field `I2C0` writer - I2C0 Secure Access"]
pub type I2c0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `WDOG0` reader - WDOG0 Secure Access"]
pub type Wdog0R = crate::BitReader;
#[doc = "Field `WDOG0` writer - WDOG0 Secure Access"]
pub type Wdog0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AMUXCP0` reader - AMUXCP0 Secure Access"]
pub type Amuxcp0R = crate::BitReader;
#[doc = "Field `AMUXCP0` writer - AMUXCP0 Secure Access"]
pub type Amuxcp0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EUSART0` reader - EUSART0 Secure Access"]
pub type Eusart0R = crate::BitReader;
#[doc = "Field `EUSART0` writer - EUSART0 Secure Access"]
pub type Eusart0W<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CRYPTOACC` reader - CRYPTOACC Secure Access"]
pub type CryptoaccR = crate::BitReader;
#[doc = "Field `CRYPTOACC` writer - CRYPTOACC Secure Access"]
pub type CryptoaccW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `AHBRADIO` reader - AHBRADIO Secure Access"]
pub type AhbradioR = crate::BitReader;
#[doc = "Field `AHBRADIO` writer - AHBRADIO Secure Access"]
pub type AhbradioW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 1 - DCDC Secure Access"]
    #[inline(always)]
    pub fn dcdc(&self) -> DcdcR {
        DcdcR::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - PDM Secure Access"]
    #[inline(always)]
    pub fn pdm(&self) -> PdmR {
        PdmR::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - RFSENSE Secure Access"]
    #[inline(always)]
    pub fn rfsense(&self) -> RfsenseR {
        RfsenseR::new(((self.bits >> 3) & 1) != 0)
    }
    #[doc = "Bit 4 - SEPUF Secure Access"]
    #[inline(always)]
    pub fn sepuf(&self) -> SepufR {
        SepufR::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - ETAMPDET Secure Access"]
    #[inline(always)]
    pub fn etampdet(&self) -> EtampdetR {
        EtampdetR::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 6 - RADIOAES Secure Access"]
    #[inline(always)]
    pub fn radioaes(&self) -> RadioaesR {
        RadioaesR::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - SMU Secure Access"]
    #[inline(always)]
    pub fn smu(&self) -> SmuR {
        SmuR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - SMUCFGNS Secure Access"]
    #[inline(always)]
    pub fn smucfgns(&self) -> SmucfgnsR {
        SmucfgnsR::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bit 9 - RTCC Secure Access"]
    #[inline(always)]
    pub fn rtcc(&self) -> RtccR {
        RtccR::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - LETIMER0 Secure Access"]
    #[inline(always)]
    pub fn letimer0(&self) -> Letimer0R {
        Letimer0R::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - IADC0 Secure Access"]
    #[inline(always)]
    pub fn iadc0(&self) -> Iadc0R {
        Iadc0R::new(((self.bits >> 11) & 1) != 0)
    }
    #[doc = "Bit 12 - ACMP0 Secure Access"]
    #[inline(always)]
    pub fn acmp0(&self) -> Acmp0R {
        Acmp0R::new(((self.bits >> 12) & 1) != 0)
    }
    #[doc = "Bit 13 - I2C0 Secure Access"]
    #[inline(always)]
    pub fn i2c0(&self) -> I2c0R {
        I2c0R::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bit 14 - WDOG0 Secure Access"]
    #[inline(always)]
    pub fn wdog0(&self) -> Wdog0R {
        Wdog0R::new(((self.bits >> 14) & 1) != 0)
    }
    #[doc = "Bit 15 - AMUXCP0 Secure Access"]
    #[inline(always)]
    pub fn amuxcp0(&self) -> Amuxcp0R {
        Amuxcp0R::new(((self.bits >> 15) & 1) != 0)
    }
    #[doc = "Bit 16 - EUSART0 Secure Access"]
    #[inline(always)]
    pub fn eusart0(&self) -> Eusart0R {
        Eusart0R::new(((self.bits >> 16) & 1) != 0)
    }
    #[doc = "Bit 17 - CRYPTOACC Secure Access"]
    #[inline(always)]
    pub fn cryptoacc(&self) -> CryptoaccR {
        CryptoaccR::new(((self.bits >> 17) & 1) != 0)
    }
    #[doc = "Bit 18 - AHBRADIO Secure Access"]
    #[inline(always)]
    pub fn ahbradio(&self) -> AhbradioR {
        AhbradioR::new(((self.bits >> 18) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PPUSATD1")
            .field("dcdc", &self.dcdc())
            .field("pdm", &self.pdm())
            .field("rfsense", &self.rfsense())
            .field("sepuf", &self.sepuf())
            .field("etampdet", &self.etampdet())
            .field("radioaes", &self.radioaes())
            .field("smu", &self.smu())
            .field("smucfgns", &self.smucfgns())
            .field("rtcc", &self.rtcc())
            .field("letimer0", &self.letimer0())
            .field("iadc0", &self.iadc0())
            .field("acmp0", &self.acmp0())
            .field("i2c0", &self.i2c0())
            .field("wdog0", &self.wdog0())
            .field("amuxcp0", &self.amuxcp0())
            .field("eusart0", &self.eusart0())
            .field("cryptoacc", &self.cryptoacc())
            .field("ahbradio", &self.ahbradio())
            .finish()
    }
}
impl W {
    #[doc = "Bit 1 - DCDC Secure Access"]
    #[inline(always)]
    pub fn dcdc(&mut self) -> DcdcW<'_, Ppusatd1Spec> {
        DcdcW::new(self, 1)
    }
    #[doc = "Bit 2 - PDM Secure Access"]
    #[inline(always)]
    pub fn pdm(&mut self) -> PdmW<'_, Ppusatd1Spec> {
        PdmW::new(self, 2)
    }
    #[doc = "Bit 3 - RFSENSE Secure Access"]
    #[inline(always)]
    pub fn rfsense(&mut self) -> RfsenseW<'_, Ppusatd1Spec> {
        RfsenseW::new(self, 3)
    }
    #[doc = "Bit 4 - SEPUF Secure Access"]
    #[inline(always)]
    pub fn sepuf(&mut self) -> SepufW<'_, Ppusatd1Spec> {
        SepufW::new(self, 4)
    }
    #[doc = "Bit 5 - ETAMPDET Secure Access"]
    #[inline(always)]
    pub fn etampdet(&mut self) -> EtampdetW<'_, Ppusatd1Spec> {
        EtampdetW::new(self, 5)
    }
    #[doc = "Bit 6 - RADIOAES Secure Access"]
    #[inline(always)]
    pub fn radioaes(&mut self) -> RadioaesW<'_, Ppusatd1Spec> {
        RadioaesW::new(self, 6)
    }
    #[doc = "Bit 7 - SMU Secure Access"]
    #[inline(always)]
    pub fn smu(&mut self) -> SmuW<'_, Ppusatd1Spec> {
        SmuW::new(self, 7)
    }
    #[doc = "Bit 8 - SMUCFGNS Secure Access"]
    #[inline(always)]
    pub fn smucfgns(&mut self) -> SmucfgnsW<'_, Ppusatd1Spec> {
        SmucfgnsW::new(self, 8)
    }
    #[doc = "Bit 9 - RTCC Secure Access"]
    #[inline(always)]
    pub fn rtcc(&mut self) -> RtccW<'_, Ppusatd1Spec> {
        RtccW::new(self, 9)
    }
    #[doc = "Bit 10 - LETIMER0 Secure Access"]
    #[inline(always)]
    pub fn letimer0(&mut self) -> Letimer0W<'_, Ppusatd1Spec> {
        Letimer0W::new(self, 10)
    }
    #[doc = "Bit 11 - IADC0 Secure Access"]
    #[inline(always)]
    pub fn iadc0(&mut self) -> Iadc0W<'_, Ppusatd1Spec> {
        Iadc0W::new(self, 11)
    }
    #[doc = "Bit 12 - ACMP0 Secure Access"]
    #[inline(always)]
    pub fn acmp0(&mut self) -> Acmp0W<'_, Ppusatd1Spec> {
        Acmp0W::new(self, 12)
    }
    #[doc = "Bit 13 - I2C0 Secure Access"]
    #[inline(always)]
    pub fn i2c0(&mut self) -> I2c0W<'_, Ppusatd1Spec> {
        I2c0W::new(self, 13)
    }
    #[doc = "Bit 14 - WDOG0 Secure Access"]
    #[inline(always)]
    pub fn wdog0(&mut self) -> Wdog0W<'_, Ppusatd1Spec> {
        Wdog0W::new(self, 14)
    }
    #[doc = "Bit 15 - AMUXCP0 Secure Access"]
    #[inline(always)]
    pub fn amuxcp0(&mut self) -> Amuxcp0W<'_, Ppusatd1Spec> {
        Amuxcp0W::new(self, 15)
    }
    #[doc = "Bit 16 - EUSART0 Secure Access"]
    #[inline(always)]
    pub fn eusart0(&mut self) -> Eusart0W<'_, Ppusatd1Spec> {
        Eusart0W::new(self, 16)
    }
    #[doc = "Bit 17 - CRYPTOACC Secure Access"]
    #[inline(always)]
    pub fn cryptoacc(&mut self) -> CryptoaccW<'_, Ppusatd1Spec> {
        CryptoaccW::new(self, 17)
    }
    #[doc = "Bit 18 - AHBRADIO Secure Access"]
    #[inline(always)]
    pub fn ahbradio(&mut self) -> AhbradioW<'_, Ppusatd1Spec> {
        AhbradioW::new(self, 18)
    }
}
#[doc = "Set peripheral bits to 1 to mark as secure access only.\n\nYou can [`read`](crate::Reg::read) this register and get [`ppusatd1::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ppusatd1::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct Ppusatd1Spec;
impl crate::RegisterSpec for Ppusatd1Spec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`ppusatd1::R`](R) reader structure"]
impl crate::Readable for Ppusatd1Spec {}
#[doc = "`write(|w| ..)` method takes [`ppusatd1::W`](W) writer structure"]
impl crate::Writable for Ppusatd1Spec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PPUSATD1 to value 0x0007_ffff"]
impl crate::Resettable for Ppusatd1Spec {
    const RESET_VALUE: u32 = 0x0007_ffff;
}
