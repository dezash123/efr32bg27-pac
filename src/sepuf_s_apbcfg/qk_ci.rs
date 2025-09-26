#[doc = "Register `QK_CI` writer"]
pub type W = crate::W<QkCiSpec>;
#[doc = "Field `QK_CI` writer - QK_CI"]
pub type QkCiW<'a, REG> = crate::BitWriter<'a, REG>;
#[cfg(feature = "debug")]
impl core::fmt::Debug for crate::generic::Reg<QkCiSpec> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "(not readable)")
    }
}
impl W {
    #[doc = "Bit 0 - QK_CI"]
    #[inline(always)]
    pub fn qk_ci(&mut self) -> QkCiW<'_, QkCiSpec> {
        QkCiW::new(self, 0)
    }
}
#[doc = "Quiddikey Code Input register\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`qk_ci::W`](W). See [API](https://docs.rs/svd2rust/#read--modify--write-api)."]
pub struct QkCiSpec;
impl crate::RegisterSpec for QkCiSpec {
    type Ux = u32;
}
#[doc = "`write(|w| ..)` method takes [`qk_ci::W`](W) writer structure"]
impl crate::Writable for QkCiSpec {
    type Safety = crate::Unsafe;
}
#[doc = "`reset()` method sets QK_CI to value 0"]
impl crate::Resettable for QkCiSpec {}
