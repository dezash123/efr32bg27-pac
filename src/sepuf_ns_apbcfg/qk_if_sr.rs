#[doc = "Register `QK_IF_SR` reader"]
pub type R = crate::R<QkIfSrSpec>;
#[doc = "Register `QK_IF_SR` writer"]
pub type W = crate::W<QkIfSrSpec>;
#[doc = "Field `IF_ERROR` reader - IF_ERROR"]
pub type IfErrorR = crate::BitReader;
#[doc = "Field `IF_ERROR` writer - IF_ERROR"]
pub type IfErrorW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `MEM_IF_ERROR` reader - MEM_IF_ERROR"]
pub type MemIfErrorR = crate::BitReader;
#[doc = "Field `MEM_IF_ERROR` writer - MEM_IF_ERROR"]
pub type MemIfErrorW<'a, REG> = crate::BitWriter<'a, REG>;
impl R {
    #[doc = "Bit 0 - IF_ERROR"]
    #[inline(always)]
    pub fn if_error(&self) -> IfErrorR {
        IfErrorR::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 7 - MEM_IF_ERROR"]
    #[inline(always)]
    pub fn mem_if_error(&self) -> MemIfErrorR {
        MemIfErrorR::new(((self.bits >> 7) & 1) != 0)
    }
}
#[cfg(feature = "debug")]
impl core::fmt::Debug for R {
    fn fmt(&self, f: &mut core::fmt::Formatter) -> core::fmt::Result {
        f.debug_struct("QK_IF_SR")
            .field("if_error", &self.if_error())
            .field("mem_if_error", &self.mem_if_error())
            .finish()
    }
}
impl W {
    #[doc = "Bit 0 - IF_ERROR"]
    #[inline(always)]
    pub fn if_error(&mut self) -> IfErrorW<'_, QkIfSrSpec> {
        IfErrorW::new(self, 0)
    }
    #[doc = "Bit 7 - MEM_IF_ERROR"]
    #[inline(always)]
    pub fn mem_if_error(&mut self) -> MemIfErrorW<'_, QkIfSrSpec> {
        MemIfErrorW::new(self, 7)
    }
}
#[doc = "Quiddikey Interface Status register\n\nYou can [`read`](crate::Reg::read) this register and get [`qk_if_sr::R`](R). You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qk_if_sr::W`](W). You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QkIfSrSpec;
impl crate::RegisterSpec for QkIfSrSpec {
    type Ux = u32;
}
#[doc = "`read()` method returns [`qk_if_sr::R`](R) reader structure"]
impl crate::Readable for QkIfSrSpec {}
#[doc = "`write(|w| ..)` method takes [`qk_if_sr::W`](W) writer structure"]
impl crate::Writable for QkIfSrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets QK_IF_SR to value 0"]
impl crate::Resettable for QkIfSrSpec {}
