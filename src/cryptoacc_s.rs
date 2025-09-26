#[repr(C)]
#[cfg_attr(feature = "debug", derive(Debug))]
#[doc = "Register block"]
pub struct RegisterBlock {
    dmactrl_fetchaddr: DmactrlFetchaddr,
    dmactrl_fetchaddrmsb: DmactrlFetchaddrmsb,
    dmactrl_fetchlen: DmactrlFetchlen,
    dmactrl_fetchtag: DmactrlFetchtag,
    dmactrl_pushaddr: DmactrlPushaddr,
    dmactrl_pushaddr_msb: DmactrlPushaddrMsb,
    dmactrl_pushlen: DmactrlPushlen,
    dmactrl_ien: DmactrlIen,
    dmactrl_ien_set: DmactrlIenSet,
    dmactrl_ien_clr: DmactrlIenClr,
    dmactrl_if: DmactrlIf,
    dmactrl_ifmasked: DmactrlIfmasked,
    dmactrl_if_clr: DmactrlIfClr,
    dmactrl_config: DmactrlConfig,
    dmactrl_start: DmactrlStart,
    dmactrl_status: DmactrlStatus,
    _reserved16: [u8; 0x03c0],
    inclips_hwcfg: InclipsHwcfg,
    ba411e_hwcfg1: Ba411eHwcfg1,
    ba411e_hwcfg2: Ba411eHwcfg2,
    ba413_hwcfg: Ba413Hwcfg,
    ba418_hwcfg: Ba418Hwcfg,
    ba419_hwcfg: Ba419Hwcfg,
    _reserved22: [u8; 0x0be8],
    ndrng_control: NdrngControl,
    ndrng_fifolevel: NdrngFifolevel,
    ndrng_fifothresh: NdrngFifothresh,
    ndrng_fifodepth: NdrngFifodepth,
    ndrng_key0: NdrngKey0,
    ndrng_key1: NdrngKey1,
    ndrng_key2: NdrngKey2,
    ndrng_key3: NdrngKey3,
    ndrng_testdata: NdrngTestdata,
    ndrng_repthres: NdrngRepthres,
    ndrng_propthres: NdrngPropthres,
    _reserved33: [u8; 0x04],
    ndrng_status: NdrngStatus,
    ndrng_initwaitval: NdrngInitwaitval,
    ndrng_disableosc0: NdrngDisableosc0,
    ndrng_disableosc1: NdrngDisableosc1,
    ndrng_swofftmrval: NdrngSwofftmrval,
    ndrng_clkdiv: NdrngClkdiv,
    ndrng_ais31conf0: NdrngAis31conf0,
    ndrng_ais31conf1: NdrngAis31conf1,
    ndrng_ais31conf2: NdrngAis31conf2,
    ndrng_ais31status: NdrngAis31status,
    ndrng_hwconfig: NdrngHwconfig,
    _reserved44: [u8; 0x24],
    ndrng_fifooutputdata: NdrngFifooutputdata,
    _reserved45: [u8; 0x0f7c],
    pk_pointers: PkPointers,
    pk_command: PkCommand,
    pk_control: PkControl,
    pk_status: PkStatus,
    _reserved49: [u8; 0x04],
    pk_timer: PkTimer,
    pk_hwconfig: PkHwconfig,
}
impl RegisterBlock {
    #[doc = "0x00 - Fetcher address (low)."]
    #[inline(always)]
    pub const fn dmactrl_fetchaddr(&self) -> &DmactrlFetchaddr {
        &self.dmactrl_fetchaddr
    }
    #[doc = "0x04 - Fetcher address (high)."]
    #[inline(always)]
    pub const fn dmactrl_fetchaddrmsb(&self) -> &DmactrlFetchaddrmsb {
        &self.dmactrl_fetchaddrmsb
    }
    #[doc = "0x08 - Fetcher request parameters."]
    #[inline(always)]
    pub const fn dmactrl_fetchlen(&self) -> &DmactrlFetchlen {
        &self.dmactrl_fetchlen
    }
    #[doc = "0x0c - Fetcher user-tag (direct mode only, not used in scatter-gather mode)."]
    #[inline(always)]
    pub const fn dmactrl_fetchtag(&self) -> &DmactrlFetchtag {
        &self.dmactrl_fetchtag
    }
    #[doc = "0x10 - Pusher address (low)."]
    #[inline(always)]
    pub const fn dmactrl_pushaddr(&self) -> &DmactrlPushaddr {
        &self.dmactrl_pushaddr
    }
    #[doc = "0x14 - Pusher address (high)."]
    #[inline(always)]
    pub const fn dmactrl_pushaddr_msb(&self) -> &DmactrlPushaddrMsb {
        &self.dmactrl_pushaddr_msb
    }
    #[doc = "0x18 - Pusher request parameters."]
    #[inline(always)]
    pub const fn dmactrl_pushlen(&self) -> &DmactrlPushlen {
        &self.dmactrl_pushlen
    }
    #[doc = "0x1c - Interrupt enable."]
    #[inline(always)]
    pub const fn dmactrl_ien(&self) -> &DmactrlIen {
        &self.dmactrl_ien
    }
    #[doc = "0x20 - Interrupt enable set."]
    #[inline(always)]
    pub const fn dmactrl_ien_set(&self) -> &DmactrlIenSet {
        &self.dmactrl_ien_set
    }
    #[doc = "0x24 - Interrupt enable clear."]
    #[inline(always)]
    pub const fn dmactrl_ien_clr(&self) -> &DmactrlIenClr {
        &self.dmactrl_ien_clr
    }
    #[doc = "0x28 - Interrupt raw status."]
    #[inline(always)]
    pub const fn dmactrl_if(&self) -> &DmactrlIf {
        &self.dmactrl_if
    }
    #[doc = "0x2c - Interrupt status."]
    #[inline(always)]
    pub const fn dmactrl_ifmasked(&self) -> &DmactrlIfmasked {
        &self.dmactrl_ifmasked
    }
    #[doc = "0x30 - Interrupt status clear."]
    #[inline(always)]
    pub const fn dmactrl_if_clr(&self) -> &DmactrlIfClr {
        &self.dmactrl_if_clr
    }
    #[doc = "0x34 - Configuration register."]
    #[inline(always)]
    pub const fn dmactrl_config(&self) -> &DmactrlConfig {
        &self.dmactrl_config
    }
    #[doc = "0x38 - Start register."]
    #[inline(always)]
    pub const fn dmactrl_start(&self) -> &DmactrlStart {
        &self.dmactrl_start
    }
    #[doc = "0x3c - Status register."]
    #[inline(always)]
    pub const fn dmactrl_status(&self) -> &DmactrlStatus {
        &self.dmactrl_status
    }
    #[doc = "0x400 - "]
    #[inline(always)]
    pub const fn inclips_hwcfg(&self) -> &InclipsHwcfg {
        &self.inclips_hwcfg
    }
    #[doc = "0x404 - "]
    #[inline(always)]
    pub const fn ba411e_hwcfg1(&self) -> &Ba411eHwcfg1 {
        &self.ba411e_hwcfg1
    }
    #[doc = "0x408 - "]
    #[inline(always)]
    pub const fn ba411e_hwcfg2(&self) -> &Ba411eHwcfg2 {
        &self.ba411e_hwcfg2
    }
    #[doc = "0x40c - "]
    #[inline(always)]
    pub const fn ba413_hwcfg(&self) -> &Ba413Hwcfg {
        &self.ba413_hwcfg
    }
    #[doc = "0x410 - "]
    #[inline(always)]
    pub const fn ba418_hwcfg(&self) -> &Ba418Hwcfg {
        &self.ba418_hwcfg
    }
    #[doc = "0x414 - "]
    #[inline(always)]
    pub const fn ba419_hwcfg(&self) -> &Ba419Hwcfg {
        &self.ba419_hwcfg
    }
    #[doc = "0x1000 - Control register"]
    #[inline(always)]
    pub const fn ndrng_control(&self) -> &NdrngControl {
        &self.ndrng_control
    }
    #[doc = "0x1004 - FIFO level register."]
    #[inline(always)]
    pub const fn ndrng_fifolevel(&self) -> &NdrngFifolevel {
        &self.ndrng_fifolevel
    }
    #[doc = "0x1008 - FIFO threshold register."]
    #[inline(always)]
    pub const fn ndrng_fifothresh(&self) -> &NdrngFifothresh {
        &self.ndrng_fifothresh
    }
    #[doc = "0x100c - FIFO depth register."]
    #[inline(always)]
    pub const fn ndrng_fifodepth(&self) -> &NdrngFifodepth {
        &self.ndrng_fifodepth
    }
    #[doc = "0x1010 - Key register (MSB)."]
    #[inline(always)]
    pub const fn ndrng_key0(&self) -> &NdrngKey0 {
        &self.ndrng_key0
    }
    #[doc = "0x1014 - Key register."]
    #[inline(always)]
    pub const fn ndrng_key1(&self) -> &NdrngKey1 {
        &self.ndrng_key1
    }
    #[doc = "0x1018 - Key register."]
    #[inline(always)]
    pub const fn ndrng_key2(&self) -> &NdrngKey2 {
        &self.ndrng_key2
    }
    #[doc = "0x101c - Key register (LSB)."]
    #[inline(always)]
    pub const fn ndrng_key3(&self) -> &NdrngKey3 {
        &self.ndrng_key3
    }
    #[doc = "0x1020 - Test data register."]
    #[inline(always)]
    pub const fn ndrng_testdata(&self) -> &NdrngTestdata {
        &self.ndrng_testdata
    }
    #[doc = "0x1024 - Repetition Test Count Cut-Off value."]
    #[inline(always)]
    pub const fn ndrng_repthres(&self) -> &NdrngRepthres {
        &self.ndrng_repthres
    }
    #[doc = "0x1028 - Adaptive Proportion Test (1024-sample window) Cut-Off value."]
    #[inline(always)]
    pub const fn ndrng_propthres(&self) -> &NdrngPropthres {
        &self.ndrng_propthres
    }
    #[doc = "0x1030 - Status register."]
    #[inline(always)]
    pub const fn ndrng_status(&self) -> &NdrngStatus {
        &self.ndrng_status
    }
    #[doc = "0x1034 - Initial wait counter value."]
    #[inline(always)]
    pub const fn ndrng_initwaitval(&self) -> &NdrngInitwaitval {
        &self.ndrng_initwaitval
    }
    #[doc = "0x1038 - Disable oscillator rings #0 to #31."]
    #[inline(always)]
    pub const fn ndrng_disableosc0(&self) -> &NdrngDisableosc0 {
        &self.ndrng_disableosc0
    }
    #[doc = "0x103c - Disable oscillator rings #32 to #63."]
    #[inline(always)]
    pub const fn ndrng_disableosc1(&self) -> &NdrngDisableosc1 {
        &self.ndrng_disableosc1
    }
    #[doc = "0x1040 - Switch off timer value."]
    #[inline(always)]
    pub const fn ndrng_swofftmrval(&self) -> &NdrngSwofftmrval {
        &self.ndrng_swofftmrval
    }
    #[doc = "0x1044 - Sample clock divider."]
    #[inline(always)]
    pub const fn ndrng_clkdiv(&self) -> &NdrngClkdiv {
        &self.ndrng_clkdiv
    }
    #[doc = "0x1048 - AIS31 configuration register 0."]
    #[inline(always)]
    pub const fn ndrng_ais31conf0(&self) -> &NdrngAis31conf0 {
        &self.ndrng_ais31conf0
    }
    #[doc = "0x104c - AIS31 configuration register 1."]
    #[inline(always)]
    pub const fn ndrng_ais31conf1(&self) -> &NdrngAis31conf1 {
        &self.ndrng_ais31conf1
    }
    #[doc = "0x1050 - AIS31 configuration register 2."]
    #[inline(always)]
    pub const fn ndrng_ais31conf2(&self) -> &NdrngAis31conf2 {
        &self.ndrng_ais31conf2
    }
    #[doc = "0x1054 - AIS31 status register."]
    #[inline(always)]
    pub const fn ndrng_ais31status(&self) -> &NdrngAis31status {
        &self.ndrng_ais31status
    }
    #[doc = "0x1058 - Hardware configuration register."]
    #[inline(always)]
    pub const fn ndrng_hwconfig(&self) -> &NdrngHwconfig {
        &self.ndrng_hwconfig
    }
    #[doc = "0x1080 - Read from any address in this range (0x80 to 0xFF) to obtain a random value."]
    #[inline(always)]
    pub const fn ndrng_fifooutputdata(&self) -> &NdrngFifooutputdata {
        &self.ndrng_fifooutputdata
    }
    #[doc = "0x2000 - Pointers register."]
    #[inline(always)]
    pub const fn pk_pointers(&self) -> &PkPointers {
        &self.pk_pointers
    }
    #[doc = "0x2004 - Command register."]
    #[inline(always)]
    pub const fn pk_command(&self) -> &PkCommand {
        &self.pk_command
    }
    #[doc = "0x2008 - Command register."]
    #[inline(always)]
    pub const fn pk_control(&self) -> &PkControl {
        &self.pk_control
    }
    #[doc = "0x200c - Status register."]
    #[inline(always)]
    pub const fn pk_status(&self) -> &PkStatus {
        &self.pk_status
    }
    #[doc = "0x2014 - Timer register."]
    #[inline(always)]
    pub const fn pk_timer(&self) -> &PkTimer {
        &self.pk_timer
    }
    #[doc = "0x2018 - Hardware configuration register."]
    #[inline(always)]
    pub const fn pk_hwconfig(&self) -> &PkHwconfig {
        &self.pk_hwconfig
    }
}
#[doc = "DMACTRL_FETCHADDR (rw) register accessor: Fetcher address (low).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_fetchaddr`] module"]
#[doc(alias = "DMACTRL_FETCHADDR")]
pub type DmactrlFetchaddr = crate::Reg<dmactrl_fetchaddr::DmactrlFetchaddrSpec>;
#[doc = "Fetcher address (low)."]
pub mod dmactrl_fetchaddr;
#[doc = "DMACTRL_FETCHADDRMSB (rw) register accessor: Fetcher address (high).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchaddrmsb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchaddrmsb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_fetchaddrmsb`] module"]
#[doc(alias = "DMACTRL_FETCHADDRMSB")]
pub type DmactrlFetchaddrmsb = crate::Reg<dmactrl_fetchaddrmsb::DmactrlFetchaddrmsbSpec>;
#[doc = "Fetcher address (high)."]
pub mod dmactrl_fetchaddrmsb;
#[doc = "DMACTRL_FETCHLEN (rw) register accessor: Fetcher request parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchlen::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchlen::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_fetchlen`] module"]
#[doc(alias = "DMACTRL_FETCHLEN")]
pub type DmactrlFetchlen = crate::Reg<dmactrl_fetchlen::DmactrlFetchlenSpec>;
#[doc = "Fetcher request parameters."]
pub mod dmactrl_fetchlen;
#[doc = "DMACTRL_FETCHTAG (rw) register accessor: Fetcher user-tag (direct mode only, not used in scatter-gather mode).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_fetchtag::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_fetchtag::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_fetchtag`] module"]
#[doc(alias = "DMACTRL_FETCHTAG")]
pub type DmactrlFetchtag = crate::Reg<dmactrl_fetchtag::DmactrlFetchtagSpec>;
#[doc = "Fetcher user-tag (direct mode only, not used in scatter-gather mode)."]
pub mod dmactrl_fetchtag;
#[doc = "DMACTRL_PUSHADDR (rw) register accessor: Pusher address (low).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_pushaddr::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_pushaddr::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_pushaddr`] module"]
#[doc(alias = "DMACTRL_PUSHADDR")]
pub type DmactrlPushaddr = crate::Reg<dmactrl_pushaddr::DmactrlPushaddrSpec>;
#[doc = "Pusher address (low)."]
pub mod dmactrl_pushaddr;
#[doc = "DMACTRL_PUSHADDR_MSB (rw) register accessor: Pusher address (high).\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_pushaddr_msb::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_pushaddr_msb::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_pushaddr_msb`] module"]
#[doc(alias = "DMACTRL_PUSHADDR_MSB")]
pub type DmactrlPushaddrMsb = crate::Reg<dmactrl_pushaddr_msb::DmactrlPushaddrMsbSpec>;
#[doc = "Pusher address (high)."]
pub mod dmactrl_pushaddr_msb;
#[doc = "DMACTRL_PUSHLEN (rw) register accessor: Pusher request parameters.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_pushlen::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_pushlen::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_pushlen`] module"]
#[doc(alias = "DMACTRL_PUSHLEN")]
pub type DmactrlPushlen = crate::Reg<dmactrl_pushlen::DmactrlPushlenSpec>;
#[doc = "Pusher request parameters."]
pub mod dmactrl_pushlen;
#[doc = "DMACTRL_IEN (rw) register accessor: Interrupt enable.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_ien::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_ien::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_ien`] module"]
#[doc(alias = "DMACTRL_IEN")]
pub type DmactrlIen = crate::Reg<dmactrl_ien::DmactrlIenSpec>;
#[doc = "Interrupt enable."]
pub mod dmactrl_ien;
#[doc = "DMACTRL_IEN_SET (w) register accessor: Interrupt enable set.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_ien_set::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_ien_set`] module"]
#[doc(alias = "DMACTRL_IEN_SET")]
pub type DmactrlIenSet = crate::Reg<dmactrl_ien_set::DmactrlIenSetSpec>;
#[doc = "Interrupt enable set."]
pub mod dmactrl_ien_set;
#[doc = "DMACTRL_IEN_CLR (w) register accessor: Interrupt enable clear.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_ien_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_ien_clr`] module"]
#[doc(alias = "DMACTRL_IEN_CLR")]
pub type DmactrlIenClr = crate::Reg<dmactrl_ien_clr::DmactrlIenClrSpec>;
#[doc = "Interrupt enable clear."]
pub mod dmactrl_ien_clr;
#[doc = "DMACTRL_IF (r) register accessor: Interrupt raw status.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_if::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_if`] module"]
#[doc(alias = "DMACTRL_IF")]
pub type DmactrlIf = crate::Reg<dmactrl_if::DmactrlIfSpec>;
#[doc = "Interrupt raw status."]
pub mod dmactrl_if;
#[doc = "DMACTRL_IFMASKED (r) register accessor: Interrupt status.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_ifmasked::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_ifmasked`] module"]
#[doc(alias = "DMACTRL_IFMASKED")]
pub type DmactrlIfmasked = crate::Reg<dmactrl_ifmasked::DmactrlIfmaskedSpec>;
#[doc = "Interrupt status."]
pub mod dmactrl_ifmasked;
#[doc = "DMACTRL_IF_CLR (w) register accessor: Interrupt status clear.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_if_clr::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_if_clr`] module"]
#[doc(alias = "DMACTRL_IF_CLR")]
pub type DmactrlIfClr = crate::Reg<dmactrl_if_clr::DmactrlIfClrSpec>;
#[doc = "Interrupt status clear."]
pub mod dmactrl_if_clr;
#[doc = "DMACTRL_CONFIG (rw) register accessor: Configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_config::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_config::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_config`] module"]
#[doc(alias = "DMACTRL_CONFIG")]
pub type DmactrlConfig = crate::Reg<dmactrl_config::DmactrlConfigSpec>;
#[doc = "Configuration register."]
pub mod dmactrl_config;
#[doc = "DMACTRL_START (w) register accessor: Start register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`dmactrl_start::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_start`] module"]
#[doc(alias = "DMACTRL_START")]
pub type DmactrlStart = crate::Reg<dmactrl_start::DmactrlStartSpec>;
#[doc = "Start register."]
pub mod dmactrl_start;
#[doc = "DMACTRL_STATUS (r) register accessor: Status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`dmactrl_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@dmactrl_status`] module"]
#[doc(alias = "DMACTRL_STATUS")]
pub type DmactrlStatus = crate::Reg<dmactrl_status::DmactrlStatusSpec>;
#[doc = "Status register."]
pub mod dmactrl_status;
#[doc = "INCLIPS_HWCFG (r) register accessor: \n\nYou can [`read`](crate::Reg::read) this register and get [`inclips_hwcfg::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@inclips_hwcfg`] module"]
#[doc(alias = "INCLIPS_HWCFG")]
pub type InclipsHwcfg = crate::Reg<inclips_hwcfg::InclipsHwcfgSpec>;
#[doc = ""]
pub mod inclips_hwcfg;
#[doc = "BA411E_HWCFG1 (r) register accessor: \n\nYou can [`read`](crate::Reg::read) this register and get [`ba411e_hwcfg1::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ba411e_hwcfg1`] module"]
#[doc(alias = "BA411E_HWCFG1")]
pub type Ba411eHwcfg1 = crate::Reg<ba411e_hwcfg1::Ba411eHwcfg1Spec>;
#[doc = ""]
pub mod ba411e_hwcfg1;
#[doc = "BA411E_HWCFG2 (r) register accessor: \n\nYou can [`read`](crate::Reg::read) this register and get [`ba411e_hwcfg2::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ba411e_hwcfg2`] module"]
#[doc(alias = "BA411E_HWCFG2")]
pub type Ba411eHwcfg2 = crate::Reg<ba411e_hwcfg2::Ba411eHwcfg2Spec>;
#[doc = ""]
pub mod ba411e_hwcfg2;
#[doc = "BA413_HWCFG (r) register accessor: \n\nYou can [`read`](crate::Reg::read) this register and get [`ba413_hwcfg::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ba413_hwcfg`] module"]
#[doc(alias = "BA413_HWCFG")]
pub type Ba413Hwcfg = crate::Reg<ba413_hwcfg::Ba413HwcfgSpec>;
#[doc = ""]
pub mod ba413_hwcfg;
#[doc = "BA418_HWCFG (r) register accessor: \n\nYou can [`read`](crate::Reg::read) this register and get [`ba418_hwcfg::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ba418_hwcfg`] module"]
#[doc(alias = "BA418_HWCFG")]
pub type Ba418Hwcfg = crate::Reg<ba418_hwcfg::Ba418HwcfgSpec>;
#[doc = ""]
pub mod ba418_hwcfg;
#[doc = "BA419_HWCFG (r) register accessor: \n\nYou can [`read`](crate::Reg::read) this register and get [`ba419_hwcfg::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ba419_hwcfg`] module"]
#[doc(alias = "BA419_HWCFG")]
pub type Ba419Hwcfg = crate::Reg<ba419_hwcfg::Ba419HwcfgSpec>;
#[doc = ""]
pub mod ba419_hwcfg;
#[doc = "NDRNG_CONTROL (rw) register accessor: Control register\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_control::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_control::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_control`] module"]
#[doc(alias = "NDRNG_CONTROL")]
pub type NdrngControl = crate::Reg<ndrng_control::NdrngControlSpec>;
#[doc = "Control register"]
pub mod ndrng_control;
#[doc = "NDRNG_FIFOLEVEL (rw) register accessor: FIFO level register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifolevel::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_fifolevel::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_fifolevel`] module"]
#[doc(alias = "NDRNG_FIFOLEVEL")]
pub type NdrngFifolevel = crate::Reg<ndrng_fifolevel::NdrngFifolevelSpec>;
#[doc = "FIFO level register."]
pub mod ndrng_fifolevel;
#[doc = "NDRNG_FIFOTHRESH (rw) register accessor: FIFO threshold register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifothresh::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_fifothresh::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_fifothresh`] module"]
#[doc(alias = "NDRNG_FIFOTHRESH")]
pub type NdrngFifothresh = crate::Reg<ndrng_fifothresh::NdrngFifothreshSpec>;
#[doc = "FIFO threshold register."]
pub mod ndrng_fifothresh;
#[doc = "NDRNG_FIFODEPTH (r) register accessor: FIFO depth register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifodepth::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_fifodepth`] module"]
#[doc(alias = "NDRNG_FIFODEPTH")]
pub type NdrngFifodepth = crate::Reg<ndrng_fifodepth::NdrngFifodepthSpec>;
#[doc = "FIFO depth register."]
pub mod ndrng_fifodepth;
#[doc = "NDRNG_KEY0 (rw) register accessor: Key register (MSB).\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_key0`] module"]
#[doc(alias = "NDRNG_KEY0")]
pub type NdrngKey0 = crate::Reg<ndrng_key0::NdrngKey0Spec>;
#[doc = "Key register (MSB)."]
pub mod ndrng_key0;
#[doc = "NDRNG_KEY1 (rw) register accessor: Key register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_key1`] module"]
#[doc(alias = "NDRNG_KEY1")]
pub type NdrngKey1 = crate::Reg<ndrng_key1::NdrngKey1Spec>;
#[doc = "Key register."]
pub mod ndrng_key1;
#[doc = "NDRNG_KEY2 (rw) register accessor: Key register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_key2`] module"]
#[doc(alias = "NDRNG_KEY2")]
pub type NdrngKey2 = crate::Reg<ndrng_key2::NdrngKey2Spec>;
#[doc = "Key register."]
pub mod ndrng_key2;
#[doc = "NDRNG_KEY3 (rw) register accessor: Key register (LSB).\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_key3::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_key3::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_key3`] module"]
#[doc(alias = "NDRNG_KEY3")]
pub type NdrngKey3 = crate::Reg<ndrng_key3::NdrngKey3Spec>;
#[doc = "Key register (LSB)."]
pub mod ndrng_key3;
#[doc = "NDRNG_TESTDATA (w) register accessor: Test data register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_testdata::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_testdata`] module"]
#[doc(alias = "NDRNG_TESTDATA")]
pub type NdrngTestdata = crate::Reg<ndrng_testdata::NdrngTestdataSpec>;
#[doc = "Test data register."]
pub mod ndrng_testdata;
#[doc = "NDRNG_REPTHRES (rw) register accessor: Repetition Test Count Cut-Off value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_repthres::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_repthres::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_repthres`] module"]
#[doc(alias = "NDRNG_REPTHRES")]
pub type NdrngRepthres = crate::Reg<ndrng_repthres::NdrngRepthresSpec>;
#[doc = "Repetition Test Count Cut-Off value."]
pub mod ndrng_repthres;
#[doc = "NDRNG_PROPTHRES (rw) register accessor: Adaptive Proportion Test (1024-sample window) Cut-Off value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_propthres::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_propthres::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_propthres`] module"]
#[doc(alias = "NDRNG_PROPTHRES")]
pub type NdrngPropthres = crate::Reg<ndrng_propthres::NdrngPropthresSpec>;
#[doc = "Adaptive Proportion Test (1024-sample window) Cut-Off value."]
pub mod ndrng_propthres;
#[doc = "NDRNG_STATUS (rw) register accessor: Status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_status`] module"]
#[doc(alias = "NDRNG_STATUS")]
pub type NdrngStatus = crate::Reg<ndrng_status::NdrngStatusSpec>;
#[doc = "Status register."]
pub mod ndrng_status;
#[doc = "NDRNG_INITWAITVAL (rw) register accessor: Initial wait counter value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_initwaitval::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_initwaitval::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_initwaitval`] module"]
#[doc(alias = "NDRNG_INITWAITVAL")]
pub type NdrngInitwaitval = crate::Reg<ndrng_initwaitval::NdrngInitwaitvalSpec>;
#[doc = "Initial wait counter value."]
pub mod ndrng_initwaitval;
#[doc = "NDRNG_DISABLEOSC0 (rw) register accessor: Disable oscillator rings #0 to #31.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_disableosc0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_disableosc0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_disableosc0`] module"]
#[doc(alias = "NDRNG_DISABLEOSC0")]
pub type NdrngDisableosc0 = crate::Reg<ndrng_disableosc0::NdrngDisableosc0Spec>;
#[doc = "Disable oscillator rings #0 to #31."]
pub mod ndrng_disableosc0;
#[doc = "NDRNG_DISABLEOSC1 (rw) register accessor: Disable oscillator rings #32 to #63.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_disableosc1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_disableosc1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_disableosc1`] module"]
#[doc(alias = "NDRNG_DISABLEOSC1")]
pub type NdrngDisableosc1 = crate::Reg<ndrng_disableosc1::NdrngDisableosc1Spec>;
#[doc = "Disable oscillator rings #32 to #63."]
pub mod ndrng_disableosc1;
#[doc = "NDRNG_SWOFFTMRVAL (rw) register accessor: Switch off timer value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_swofftmrval::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_swofftmrval::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_swofftmrval`] module"]
#[doc(alias = "NDRNG_SWOFFTMRVAL")]
pub type NdrngSwofftmrval = crate::Reg<ndrng_swofftmrval::NdrngSwofftmrvalSpec>;
#[doc = "Switch off timer value."]
pub mod ndrng_swofftmrval;
#[doc = "NDRNG_CLKDIV (rw) register accessor: Sample clock divider.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_clkdiv::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_clkdiv::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_clkdiv`] module"]
#[doc(alias = "NDRNG_CLKDIV")]
pub type NdrngClkdiv = crate::Reg<ndrng_clkdiv::NdrngClkdivSpec>;
#[doc = "Sample clock divider."]
pub mod ndrng_clkdiv;
#[doc = "NDRNG_AIS31CONF0 (rw) register accessor: AIS31 configuration register 0.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31conf0::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31conf0::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_ais31conf0`] module"]
#[doc(alias = "NDRNG_AIS31CONF0")]
pub type NdrngAis31conf0 = crate::Reg<ndrng_ais31conf0::NdrngAis31conf0Spec>;
#[doc = "AIS31 configuration register 0."]
pub mod ndrng_ais31conf0;
#[doc = "NDRNG_AIS31CONF1 (rw) register accessor: AIS31 configuration register 1.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31conf1::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31conf1::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_ais31conf1`] module"]
#[doc(alias = "NDRNG_AIS31CONF1")]
pub type NdrngAis31conf1 = crate::Reg<ndrng_ais31conf1::NdrngAis31conf1Spec>;
#[doc = "AIS31 configuration register 1."]
pub mod ndrng_ais31conf1;
#[doc = "NDRNG_AIS31CONF2 (rw) register accessor: AIS31 configuration register 2.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31conf2::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31conf2::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_ais31conf2`] module"]
#[doc(alias = "NDRNG_AIS31CONF2")]
pub type NdrngAis31conf2 = crate::Reg<ndrng_ais31conf2::NdrngAis31conf2Spec>;
#[doc = "AIS31 configuration register 2."]
pub mod ndrng_ais31conf2;
#[doc = "NDRNG_AIS31STATUS (rw) register accessor: AIS31 status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_ais31status::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`ndrng_ais31status::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_ais31status`] module"]
#[doc(alias = "NDRNG_AIS31STATUS")]
pub type NdrngAis31status = crate::Reg<ndrng_ais31status::NdrngAis31statusSpec>;
#[doc = "AIS31 status register."]
pub mod ndrng_ais31status;
#[doc = "NDRNG_HWCONFIG (r) register accessor: Hardware configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_hwconfig::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_hwconfig`] module"]
#[doc(alias = "NDRNG_HWCONFIG")]
pub type NdrngHwconfig = crate::Reg<ndrng_hwconfig::NdrngHwconfigSpec>;
#[doc = "Hardware configuration register."]
pub mod ndrng_hwconfig;
#[doc = "NDRNG_FIFOOUTPUTDATA (r) register accessor: Read from any address in this range (0x80 to 0xFF) to obtain a random value.\n\nYou can [`read`](crate::Reg::read) this register and get [`ndrng_fifooutputdata::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@ndrng_fifooutputdata`] module"]
#[doc(alias = "NDRNG_FIFOOUTPUTDATA")]
pub type NdrngFifooutputdata = crate::Reg<ndrng_fifooutputdata::NdrngFifooutputdataSpec>;
#[doc = "Read from any address in this range (0x80 to 0xFF) to obtain a random value."]
pub mod ndrng_fifooutputdata;
#[doc = "PK_POINTERS (rw) register accessor: Pointers register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_pointers::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_pointers::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pk_pointers`] module"]
#[doc(alias = "PK_POINTERS")]
pub type PkPointers = crate::Reg<pk_pointers::PkPointersSpec>;
#[doc = "Pointers register."]
pub mod pk_pointers;
#[doc = "PK_COMMAND (rw) register accessor: Command register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_command::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_command::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pk_command`] module"]
#[doc(alias = "PK_COMMAND")]
pub type PkCommand = crate::Reg<pk_command::PkCommandSpec>;
#[doc = "Command register."]
pub mod pk_command;
#[doc = "PK_CONTROL (w) register accessor: Command register.\n\nYou can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_control::W`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pk_control`] module"]
#[doc(alias = "PK_CONTROL")]
pub type PkControl = crate::Reg<pk_control::PkControlSpec>;
#[doc = "Command register."]
pub mod pk_control;
#[doc = "PK_STATUS (r) register accessor: Status register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_status::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pk_status`] module"]
#[doc(alias = "PK_STATUS")]
pub type PkStatus = crate::Reg<pk_status::PkStatusSpec>;
#[doc = "Status register."]
pub mod pk_status;
#[doc = "PK_TIMER (rw) register accessor: Timer register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_timer::R`]. You can [`reset`](crate::Reg::reset), [`write`](crate::Reg::write), [`write_with_zero`](crate::Reg::write_with_zero) this register using [`pk_timer::W`]. You can also [`modify`](crate::Reg::modify) this register. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pk_timer`] module"]
#[doc(alias = "PK_TIMER")]
pub type PkTimer = crate::Reg<pk_timer::PkTimerSpec>;
#[doc = "Timer register."]
pub mod pk_timer;
#[doc = "PK_HWCONFIG (r) register accessor: Hardware configuration register.\n\nYou can [`read`](crate::Reg::read) this register and get [`pk_hwconfig::R`]. See [API](https://docs.rs/svd2rust/#read--modify--write-api).\n\nFor information about available fields see [`mod@pk_hwconfig`] module"]
#[doc(alias = "PK_HWCONFIG")]
pub type PkHwconfig = crate::Reg<pk_hwconfig::PkHwconfigSpec>;
#[doc = "Hardware configuration register."]
pub mod pk_hwconfig;
