#[doc = "Register `PK_POINTERS` reader"]
pub type R = crate::R<PkPointersSpec>;
#[doc = "Register `PK_POINTERS` writer"]
pub type W = crate::W<PkPointersSpec>;
#[doc = "Field `OPPTRA` reader - OPPTRA"]
pub type OpptraR = crate::FieldReader;
#[doc = "Field `OPPTRA` writer - OPPTRA"]
pub type OpptraW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `OPPTRB` reader - OPPTRB"]
pub type OpptrbR = crate::FieldReader;
#[doc = "Field `OPPTRB` writer - OPPTRB"]
pub type OpptrbW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `OPPTRC` reader - OPPTRC"]
pub type OpptrcR = crate::FieldReader;
#[doc = "Field `OPPTRC` writer - OPPTRC"]
pub type OpptrcW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
#[doc = "Field `OPPTRN` reader - OPPTRN"]
pub type OpptrnR = crate::FieldReader;
#[doc = "Field `OPPTRN` writer - OPPTRN"]
pub type OpptrnW<'a, REG> = crate::FieldWriter<'a, REG, 4>;
impl R {
    #[doc = "Bits 0:3 - OPPTRA"]
    #[inline(always)]
    pub fn opptra(&self) -> OpptraR {
        OpptraR::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 8:11 - OPPTRB"]
    #[inline(always)]
    pub fn opptrb(&self) -> OpptrbR {
        OpptrbR::new(((self.bits >> 8) & 0x0f) as u8)
    }
    #[doc = "Bits 16:19 - OPPTRC"]
    #[inline(always)]
    pub fn opptrc(&self) -> OpptrcR {
        OpptrcR::new(((self.bits >> 16) & 0x0f) as u8)
    }
    #[doc = "Bits 24:27 - OPPTRN"]
    #[inline(always)]
    pub fn opptrn(&self) -> OpptrnR {
        OpptrnR::new(((self.bits >> 24) & 0x0f) as u8)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("PK_POINTERS")
            .field("opptra", &self.opptra())
            .field("opptrb", &self.opptrb())
            .field("opptrc", &self.opptrc())
            .field("opptrn", &self.opptrn())
            .finish()
    }
}
impl W {
    #[doc = "Bits 0:3 - OPPTRA"]
    #[inline(always)]
    pub fn opptra(&mut self) -> OpptraW<'_, PkPointersSpec> {
        OpptraW::new(self, 0)
    }
    #[doc = "Bits 8:11 - OPPTRB"]
    #[inline(always)]
    pub fn opptrb(&mut self) -> OpptrbW<'_, PkPointersSpec> {
        OpptrbW::new(self, 8)
    }
    #[doc = "Bits 16:19 - OPPTRC"]
    #[inline(always)]
    pub fn opptrc(&mut self) -> OpptrcW<'_, PkPointersSpec> {
        OpptrcW::new(self, 16)
    }
    #[doc = "Bits 24:27 - OPPTRN"]
    #[inline(always)]
    pub fn opptrn(&mut self) -> OpptrnW<'_, PkPointersSpec> {
        OpptrnW::new(self, 24)
    }
}
#[doc = "Pointers register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_pointers::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_pointers::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct PkPointersSpec;
impl crate::RegisterSpec for PkPointersSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`pk_pointers::R`](R) reader structure"]
impl crate::Readable for PkPointersSpec {}
#[doc = "`write(|w| ..)` method takes [`pk_pointers::W`](W) writer structure"]
impl crate::Writable for PkPointersSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets PK_POINTERS to value 0"]
impl crate::Resettable for PkPointersSpec {}
