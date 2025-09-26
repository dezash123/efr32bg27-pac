#[doc = "Register `PK_COMMAND` reader"]
pub type R = crate::R<PkCommandSpec>;
#[doc = "Register `PK_COMMAND` writer"]
pub type W = crate::W<PkCommandSpec>;
#[doc = "Field `OPEADDR` reader - OPEADDR"]
pub type OpeaddrR = crate::FieldReader;
#[doc = "Field `OPEADDR` writer - OPEADDR"]
pub type OpeaddrW<'a, REG> = crate::FieldWriter<'a, REG, 7>;
#[doc = "Field `FIELDF` reader - FIELDF"]
pub type FieldfR = crate::BitReader;
#[doc = "Field `FIELDF` writer - FIELDF"]
pub type FieldfW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `OPBYTESM1` reader - OPBYTESM1"]
pub type Opbytesm1R = crate::FieldReader<u16>;
#[doc = "Field `OPBYTESM1` writer - OPBYTESM1"]
pub type Opbytesm1W<'a, REG> = crate::FieldWriter<'a, REG, 11, u16>;
#[doc = "Field `SELCURVE` reader - SELCURVE"]
pub type SelcurveR = crate::FieldReader;
#[doc = "Field `SELCURVE` writer - SELCURVE"]
pub type SelcurveW<'a, REG> = crate::FieldWriter<'a, REG, 3>;
#[doc = "Field `RANDKE` reader - RANDKE"]
pub type RandkeR = crate::BitReader;
#[doc = "Field `RANDKE` writer - RANDKE"]
pub type RandkeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `RANDPROJ` reader - RANDPROJ"]
pub type RandprojR = crate::BitReader;
#[doc = "Field `RANDPROJ` writer - RANDPROJ"]
pub type RandprojW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `EDWARDS` reader - EDWARDS"]
pub type EdwardsR = crate::BitReader;
#[doc = "Field `EDWARDS` writer - EDWARDS"]
pub type EdwardsW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `BUFSEL` reader - BUFSEL"]
pub type BufselR = crate::BitReader;
#[doc = "Field `BUFSEL` writer - BUFSEL"]
pub type BufselW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `SWAPBYTES` reader - SWAPBYTES"]
pub type SwapbytesR = crate::BitReader;
#[doc = "Field `SWAPBYTES` writer - SWAPBYTES"]
pub type SwapbytesW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLAGA` reader - FLAGA"]
pub type FlagaR = crate::BitReader;
#[doc = "Field `FLAGA` writer - FLAGA"]
pub type FlagaW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `FLAGB` reader - FLAGB"]
pub type FlagbR = crate::BitReader;
#[doc = "Field `FLAGB` writer - FLAGB"]
pub type FlagbW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `CALCR2` reader - CALCR2"]
pub type Calcr2R = crate::BitReader;
#[doc = "Field `CALCR2` writer - CALCR2"]
pub type Calcr2W<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bits 0:6 - OPEADDR"]
    #[inline(always)]
    pub fn opeaddr(&self) -> OpeaddrR {
        OpeaddrR::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - FIELDF"]
    #[inline(always)]
    pub fn fieldf(&self) -> FieldfR {
        FieldfR::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bits 8:18 - OPBYTESM1"]
    #[inline(always)]
    pub fn opbytesm1(&self) -> Opbytesm1R {
        Opbytesm1R::new(((self.bits >> 8) & 0x07ff) as u16)
    }
    #[doc = "Bits 20:22 - SELCURVE"]
    #[inline(always)]
    pub fn selcurve(&self) -> SelcurveR {
        SelcurveR::new(((self.bits >> 20) & 7) as u8)
    }
    #[doc = "Bit 24 - RANDKE"]
    #[inline(always)]
    pub fn randke(&self) -> RandkeR {
        RandkeR::new(((self.bits >> 24) & 1) != 0)
    }
    #[doc = "Bit 25 - RANDPROJ"]
    #[inline(always)]
    pub fn randproj(&self) -> RandprojR {
        RandprojR::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - EDWARDS"]
    #[inline(always)]
    pub fn edwards(&self) -> EdwardsR {
        EdwardsR::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bit 27 - BUFSEL"]
    #[inline(always)]
    pub fn bufsel(&self) -> BufselR {
        BufselR::new(((self.bits >> 27) & 1) != 0)
    }
    #[doc = "Bit 28 - SWAPBYTES"]
    #[inline(always)]
    pub fn swapbytes(&self) -> SwapbytesR {
        SwapbytesR::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - FLAGA"]
    #[inline(always)]
    pub fn flaga(&self) -> FlagaR {
        FlagaR::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - FLAGB"]
    #[inline(always)]
    pub fn flagb(&self) -> FlagbR {
        FlagbR::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - CALCR2"]
    #[inline(always)]
    pub fn calcr2(&self) -> Calcr2R {
        Calcr2R::new(((self.bits >> 31) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PK_COMMAND")
            .field("opeaddr", &self.opeaddr())
            .field("fieldf", &self.fieldf())
            .field("opbytesm1", &self.opbytesm1())
            .field("selcurve", &self.selcurve())
            .field("randke", &self.randke())
            .field("randproj", &self.randproj())
            .field("edwards", &self.edwards())
            .field("bufsel", &self.bufsel())
            .field("swapbytes", &self.swapbytes())
            .field("flaga", &self.flaga())
            .field("flagb", &self.flagb())
            .field("calcr2", &self.calcr2())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:6 - OPEADDR"]
    #[inline(always)]
    pub fn opeaddr(&mut self) -> OpeaddrW<'_, PkCommandSpec> {
        OpeaddrW::new(self, 0)
    }
    #[doc = "Bit 7 - FIELDF"]
    #[inline(always)]
    pub fn fieldf(&mut self) -> FieldfW<'_, PkCommandSpec> {
        FieldfW::new(self, 7)
    }
    #[doc = "Bits 8:18 - OPBYTESM1"]
    #[inline(always)]
    pub fn opbytesm1(&mut self) -> Opbytesm1W<'_, PkCommandSpec> {
        Opbytesm1W::new(self, 8)
    }
    #[doc = "Bits 20:22 - SELCURVE"]
    #[inline(always)]
    pub fn selcurve(&mut self) -> SelcurveW<'_, PkCommandSpec> {
        SelcurveW::new(self, 20)
    }
    #[doc = "Bit 24 - RANDKE"]
    #[inline(always)]
    pub fn randke(&mut self) -> RandkeW<'_, PkCommandSpec> {
        RandkeW::new(self, 24)
    }
    #[doc = "Bit 25 - RANDPROJ"]
    #[inline(always)]
    pub fn randproj(&mut self) -> RandprojW<'_, PkCommandSpec> {
        RandprojW::new(self, 25)
    }
    #[doc = "Bit 26 - EDWARDS"]
    #[inline(always)]
    pub fn edwards(&mut self) -> EdwardsW<'_, PkCommandSpec> {
        EdwardsW::new(self, 26)
    }
    #[doc = "Bit 27 - BUFSEL"]
    #[inline(always)]
    pub fn bufsel(&mut self) -> BufselW<'_, PkCommandSpec> {
        BufselW::new(self, 27)
    }
    #[doc = "Bit 28 - SWAPBYTES"]
    #[inline(always)]
    pub fn swapbytes(&mut self) -> SwapbytesW<'_, PkCommandSpec> {
        SwapbytesW::new(self, 28)
    }
    #[doc = "Bit 29 - FLAGA"]
    #[inline(always)]
    pub fn flaga(&mut self) -> FlagaW<'_, PkCommandSpec> {
        FlagaW::new(self, 29)
    }
    #[doc = "Bit 30 - FLAGB"]
    #[inline(always)]
    pub fn flagb(&mut self) -> FlagbW<'_, PkCommandSpec> {
        FlagbW::new(self, 30)
    }
    #[doc = "Bit 31 - CALCR2"]
    #[inline(always)]
    pub fn calcr2(&mut self) -> Calcr2W<'_, PkCommandSpec> {
        Calcr2W::new(self, 31)
    }
}
#[doc = "Command register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_command::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_command::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PkCommandSpec;
impl crate::RegisterSpec for PkCommandSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pk_command::R`](R) reader structure"]
impl crate::Readable for PkCommandSpec {}
#[doc = "`write(|w| ..)` method takes [`pk_command::W`](W) writer structure"]
impl crate::Writable for PkCommandSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PK_COMMAND to value 0"]
impl crate::Resettable for PkCommandSpec {}
