#[doc = "Register `QK_CR` writer"]
pub type W = crate::W<QkCrSpec>;
#[doc = "Field `QK_ZEROIZE` writer - QK_ZEROIZE"]
pub type QkZeroizeW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `QK_ENROLL` writer - QK_ENROLL"]
pub type QkEnrollW<'a, REG> = crate::BitWriter<'a, REG>;
#[doc = "Field `QK_START` writer - QK_START"]
pub type QkStartW<'a, REG> = crate::BitWriter<'a, REG>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<QkCrSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bit 0 - QK_ZEROIZE"]
    #[inline(always)]
    pub fn qk_zeroize(&mut self) -> QkZeroizeW<'_, QkCrSpec> {
        QkZeroizeW::new(self, 0)
    }
    #[doc = "Bit 1 - QK_ENROLL"]
    #[inline(always)]
    pub fn qk_enroll(&mut self) -> QkEnrollW<'_, QkCrSpec> {
        QkEnrollW::new(self, 1)
    }
    #[doc = "Bit 2 - QK_START"]
    #[inline(always)]
    pub fn qk_start(&mut self) -> QkStartW<'_, QkCrSpec> {
        QkStartW::new(self, 2)
    }
}
#[doc = "Quiddikey Control register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qk_cr::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QkCrSpec;
impl crate::RegisterSpec for QkCrSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`qk_cr::W`](W) writer structure"]
impl crate::Writable for QkCrSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets QK_CR to value 0"]
impl crate::Resettable for QkCrSpec {}
