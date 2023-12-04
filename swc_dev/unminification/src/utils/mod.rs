use crate::TransformWebpackVisitor;
use swc_core::ecma::{
	ast::*,
	atoms::{js_word, JsWord},
	visit::{VisitMut, VisitMutWith},
};

pub(crate) mod _array_like_to_array;
pub(crate) mod _assert_this_initialized;
pub(crate) mod _async_generator_step;
pub(crate) mod _class_call_check;
pub(crate) mod _define_properties;
pub(crate) mod _define_property;
pub(crate) mod _get_prototype_of;
pub(crate) mod _object_spread;
pub(crate) mod _set_prototype_of;
pub(crate) mod _typeof;

#[macro_export]
macro_rules! add_to_rename_self {
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident) => {
		if $self.rename.contains_key(&$to_rename.to_id()) {
			if $self.rename.get(&$to_rename.to_id()).unwrap().to_string() != $new_name.to_string() {
				if false {
					println!(
						"\x1b[93m[{}] already renamed {} to {} (tried {})\x1b[0m",
						$thing,
						$to_rename.sym.to_string(),
						$self.rename.get(&$to_rename.to_id()).unwrap().to_string(),
						JsWord::from($new_name)
					);
				}
			}
		} else {
			add_to_rename_self!($self, $thing, $to_rename, $new_name, true);
		}
	};

	// ignore check
	($self:ident, $thing:literal, $to_rename:ident, $new_name:ident, true) => {
		if false {
			println!("[{}] renaming {} to {}", $thing, $to_rename.sym.to_string(), JsWord::from($new_name));
		}
		$self.rename.insert($to_rename.to_id(), JsWord::from($new_name));
	};
}

#[macro_export]
/// Matches an expression that can optionally be wrapped in parentheses.
macro_rules! opt_paren {
	($match:pat_param) => {
		box Expr::Paren(ParenExpr { expr: $match, .. }) | $match
	};
}

#[macro_export]
macro_rules! ident_eq {
	($a:ident, $b:ident) => {
		$a.to_id() == $b.to_id()
	};

	($js_word:ident, $name:literal) => {
		$js_word.sym.to_string() == $name
	};
}

#[macro_export]
macro_rules! word_eq {
	($js_word:ident, $name:literal) => {
		$js_word.to_string() == $name
	};
}

#[macro_export]
macro_rules! is_true {
	() => {
		Expr::Lit(Lit::Bool(Bool { value: true, .. }))
			| Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
				..
			})
	};
}

#[macro_export]
macro_rules! is_false {
	() => {
		Expr::Lit(Lit::Bool(Bool { value: false, .. }))
			| Expr::Unary(UnaryExpr {
				op: op!("!"),
				arg: box Expr::Lit(Lit::Num(Number { value: 1.0, .. })),
				..
			})
	};
}

#[macro_export]
macro_rules! is_undefined {
	() => {
		Expr::Ident(Ident { sym: js_word!("undefined"), .. })
			| Expr::Unary(UnaryExpr {
				op: op!("void"),
				arg: box Expr::Lit(Lit::Num(Number { value: 0.0, .. })),
				..
			})
	};
}

// _asyncToGenerator

// _objectSpreadProps
// _createClass

impl TransformWebpackVisitor<'_, '_> {
	fn handle_fn_decl(&mut self, e: &mut FnDecl) {
		if self._array_like_to_array(e) {
			return;
		}
		if self._class_call_check(e) {
			return;
		}
		if self._define_properties(e) {
			return;
		}
		if self._define_property(e) {
			return;
		}
		if self._get_prototype_of(e) {
			return;
		}
		if self._set_prototype_of(e) {
			return;
		}
		if self._object_spread(e) {
			return;
		}
		if self._async_generator_step(e) {
			return;
		}
		if self._assert_this_initialized(e) {
			return;
		}
	}

	fn handle_var_fn(&mut self, e: &mut VarDeclarator) {
		if self._typeof(e) {
			return;
		}
	}
}

impl VisitMut for TransformWebpackVisitor<'_, '_> {
	fn visit_mut_expr(&mut self, e: &mut Expr) {
		e.visit_mut_children_with(self);

		macro_rules! add_to_rename {
			($thing:literal, $to_rename:ident, $new_name:ident) => {
				add_to_rename_self!(self, $thing, $to_rename, $new_name);
			};
		}

		match e {
			// `exports.SuperCoolExport = a` -> `exports.SuperCoolExport = SuperCoolExport`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(Ident { sym: ref sym_exports, .. }),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}))),
				right: box Expr::Ident(ref assigned @ Ident { .. }),
				..
			}) if self.ids.len() > 1 && sym_exports.to_string() == self.ids[1].0.to_string() && assigned.sym != js_word!("undefined") => {
				add_to_rename!("export", assigned, sym_prop_name);
			}

			// `a.displayName = "SuperCoolComponent"` -> `SuperCoolComponent.displayName = "SuperCoolComponent"`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: PatOrExpr::Pat(box Pat::Expr(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(ref component @ Ident { .. }),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}))),
				right: box Expr::Lit(Lit::Str(Str { value: ref display_name, .. })),
				..
			}) if sym_prop_name.to_string() == "displayName" && !display_name.to_string().contains(' ') && !display_name.to_string().contains('.') => {
				add_to_rename!("component", component, display_name);
				// println!("Component {} found in module {}", display_name.to_string(), self.module);
			}

			// `t = a.key` -> `key = a.key`
			Expr::Assign(AssignExpr {
				op: op!("="),
				left: PatOrExpr::Pat(box Pat::Ident(BindingIdent { id: ref to_rename, .. })),
				right: box Expr::Member(MemberExpr {
					obj: box Expr::Ident(_) | box Expr::This(_),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				}),
				..
			}) if sym_prop_name.to_string() != "undefined" && sym_prop_name.to_string() != "null" && to_rename.sym.to_string().len() < 3 => {
				add_to_rename!("destructure-assign", to_rename, sym_prop_name);
			}
			_ => {}
		}
	}

	#[allow(illegal_floating_point_literal_pattern)]
	fn visit_mut_var_declarator(&mut self, e: &mut VarDeclarator) {
		e.visit_mut_children_with(self);

		match e {
			// `var a = b.key` -> `var key = b.key`
			VarDeclarator {
				name: Pat::Ident(BindingIdent { id: ref to_rename, .. }),
				init: Option::Some(box Expr::Member(MemberExpr {
					obj: box Expr::Ident(_) | box Expr::This(_),
					prop: MemberProp::Ident(Ident { sym: ref sym_prop_name, .. }),
					..
				})),
				..
			} if sym_prop_name.to_string() != "undefined" && sym_prop_name.to_string() != "null" && to_rename.sym.to_string().len() < 3 => {
				add_to_rename_self!(self, "destructure-var", to_rename, sym_prop_name);
			}

			VarDeclarator {
				name: Pat::Ident(_),
				init: Option::Some(box Expr::Fn(FnExpr {
					function: box Function { params: _, body: Some(_), .. },
					..
				})),
				..
			} => {
				self.handle_var_fn(e);
			}

			// ex. `var React = require(667294)`
			VarDeclarator {
				name: Pat::Ident(to_rename),
				init: Option::Some(box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Ident(callee)), // require
					args,
					..
				})),
				..
			} if self.ids.len() == 3 && callee.to_id() == self.ids[2] && args.len() == 1 => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Lit(Lit::Str(Str { value, .. })),
					spread: Option::None,
				}] => {
					let mod_name = match value.to_string().as_str() {
						// ordered by usage as of 12/23/2022
						"884691" => Some("React"),
						"37983" => Some("jsx_runtime"),
						"49111" => Some("Constants"),
						"222007" => None,
						"782340" => Some("LanguageThingy1"),
						"77078" => Some("Components"),
						/* 461061.0 => Some("Constants"),
											   785893.0 => Some("jsx_runtime"),
											   791462.0 => Some("Dispatch"),
											   173436.0 => Some("DispatcherInstance"),
											   959797.0 => Some("LanguageThingy"),
											   294184.0 => Some("classnames"),
											   496486.0 => Some("lodash"),
											   240243.0 => None, // ???
											   335366.0 => None, // ???
											   730381.0 => Some("moment"),
											   932847.0 => Some("AnalyticsUtils"),
											   675860.0 => Some("REST"),
											   897576.0 => None, // ??? - generator stuff
											   629590.0 => None, // ???
											   441143.0 => Some("invariant"),
											   757987.0 => Some("Tooltip"),
											   191940.0 => Some("Styling"),            // ?name
											   742269.0 => Some("PlatformUtils"),      // ?name
											   553494.0 => Some("ExperimentsThingy"),  // ?name
											   536419.0 => Some("ExperimentsThingy1"), // reexport
											   90816.0 => Some("assertion"),           // custom
											   298716.0 => Some("Constants2"),         // check if the constants are themed
											   832010.0 => None,                       // ???

											   832691.0 => None, // <--- this might be for the ctrl+shift+o dev tools panel

											   937026.0 => Some("sentry"), // not positive
											   391809.0 => Some("Logger"),
											   776319.0 => Some("ClipboardUtils"),

											   /* Anything with a `displayName` set to a string literal */
											   381807.0 => Some("UserSettingsModalStore"),
											   400055.0 => Some("ApplicationStoreUserSettingsStore"),
											   775584.0 => Some("NewPaymentSourceStore"),
											   915004.0 => Some("PaymentAuthenticationStore"),
											   792018.0 => Some("PurchaseTokenAuthStore"),
											   891983.0 => Some("NitroductionOnboardingStore"),
											   850622.0 => Some("MaskedLinkStore"),
											   292074.0 => Some("GuildSettingsStore"),
											   814071.0 => Some("GuildBoostSlotStore"),
											   339678.0 => Some("UserTrialStore"),
											   427679.0 => Some("GuildRoleMemberCountStore"),
											   630206.0 => Some("UserAffinitiesStore"),
											   488076.0 => Some("FrecencyStore"),
											   267097.0 => Some("ChannelNoticeStoreBase"),
											   604943.0 => Some("CloudSyncStore"),
											   666432.0 => Some("InteractionStore"),
											   315235.0 => Some("GuildRoleConnectionEligibilityStore"),
											   376745.0 => Some("LocalInteractionComponentStateStore"),
											   9080.0 => Some("ForumPostUnreadCountStore"),
											   215219.0 => Some("ForumSearchStore"),
											   475823.0 => Some("TypingStore"),
											   18700.0 => Some("DefaultRouteStore"),
											   447887.0 => Some("GiftCodeStore"),
											   278641.0 => Some("ChannelPinsStore"),
											   718862.0 => Some("GIFPickerViewStore"),
											   312220.0 => Some("GuildPopoutStore"),
											   421749.0 => Some("ApplicationCommandRegistryStore"),
											   307914.0 => Some("ApplicationCommandSearchStore"),
											   130462.0 => Some("ApplicationSubscriptionChannelNoticeStore"),
											   835104.0 => Some("ApplicationSubscriptionStore"),
											   75736.0 => Some("ApplicationStore"),
											   11870.0 => Some("PendingReplyStore"),
											   992141.0 => Some("ChannelMemberStore"),
											   960384.0 => Some("NoteStore"),
											   493925.0 => Some("UserSettingsAccountStore"),
											   167122.0 => Some("ActivityLauncherStore"),
											   992054.0 => Some("EventDirectoryStore"),
											   864779.0 => Some("SendMessageOptionsStore"),
											   641645.0 => Some("TTSStore"),
											   884021.0 => Some("ActivityInviteEducationStore"),
											   945534.0 => Some("DropsStore"),
											   536989.0 => Some("NewlyAddedEmojiStore"),
											   277266.0 => Some("FavoritesSuggestionStore"),
											   121764.0 => Some("ChannelListStore"),
											   335520.0 => Some("ChannelListVoiceCategoryStore"),
											   267651.0 => Some("GuildUnreadSettingsStore"),
											   782226.0 => Some("AutoUpdateStores"), // SearchAutocompleteStore & AutoUpdateStore
											   741200.0 => Some("MessageTODOStore"),
											   883126.0 => Some("BurstReactionEffectsStore"),
											   739388.0 => Some("BurstReactionStore"),
											   30581.0 => Some("ChannelFollowingPublishBumpStore"),
											   26271.0 => Some("NewChannelsStore"),
											   925741.0 => Some("RecentMentionsStore"),
											   526967.0 => Some("NotificationCenterStore"),
											   437686.0 => Some("AuthorizedAppsStore"),
											   565995.0 => Some("ChangeLogStore"),
											   660582.0 => Some("CollapsedVoiceChannelStore"),
											   985009.0 => Some("EditMessageStore"),
											   489571.0 => Some("GamePartyStore"),
											   9906.0 => Some("GuildReadStateStore"),
											   478063.0 => Some("MessageReactionsStore"),
											   453023.0 => Some("PremiumMarketingSurfaceStore"),
											   413494.0 => Some("PremiumPromoStore"),
											   542433.0 => Some("MaintenanceStore"),
											   149643.0 => Some("SurveyStore"),
											   57712.0 => Some("UserRequiredActionStore"),
											   621593.0 => Some("ApplicationStoreLocationStore"),
											   48812.0 => Some("ApplicationStoreSettingsStore"),
											   808018.0 => Some("SKUPaymentModalStore"),
											   884825.0 => Some("StoreListingStore"),
											   974949.0 => Some("AppViewStore"),
											   588474.0 => Some("DispatchApplicationErrorStore"),
											   // 450807.0 => Some("SubscriptionRemindersStore"),
											   // 450807.0 => Some("DetectedOffPlatformPremiumPerksStore"),
											   // 450807.0 => Some("NoticeStore"),
											   292607.0 => Some("DiscoverGuildChecklistStore"),
											   76846.0 => Some("GuildDiscoveryCategoryStore"),
											   922780.0 => Some("GuildJoinRequestStoreV2"),
											   43835.0 => Some("GuildSettingsIntegrationsStore"),
											   // 49497.0 => Some("GuildRoleConnectionsConfigurationStore"),
											   // 49497.0 => Some("GuildSettingsRolesStore"),
											   805282.0 => Some("IntegrationPermissionStore"),
											   56320.0 => Some("IntegrationPermissionStore"),
											   574503.0 => Some("GuildSettingsDefaultChannelsStore"),
											   366563.0 => Some("GuildSettingsOnboardingPromptsStore"),
											   // 846116.0 => Some("GuildSettingsAuditLogStore"),
											   // 846116.0 => Some("GuildSettingsEmojiStore"),
											   // 846116.0 => Some("WelcomeScreenSettingsStore"),
											   // 846116.0 => Some("GuildSettingsAnalyticsStore"),
											   // 846116.0 => Some("GuildSettingsVanityURLStore"),
											   // 846116.0 => Some("GuildSettingsOnboardingStore"),
											   // 846116.0 => Some("DiscoverGuildsStore"),
											   // 846116.0 => Some("PartnerRequirementsStore"),
											   // 846116.0 => Some("GuildSettingsTemplateMetadataStore_"),
											   352721.0 => Some("CommandsMigrationStore"),
											   129230.0 => Some("AppliedGuildBoostStore"),
											   585771.0 => Some("MFAStore"),
											   642793.0 => Some("WebhooksStore"),
											   511479.0 => Some("GuildPromptsStore"),
											   455591.0 => Some("SpamMessageAcceptStore"),
											   300376.0 => Some("LurkerModePopoutStore"),
											   924750.0 => Some("InviteModalStore"),
											   // 994858.0 => Some("PTOStore"),
											   // 994858.0 => Some("IntegrationQueryStore"),
											   256416.0 => Some("ClipsStore"),
											   325589.0 => Some("GuildDirectorySearchStore"),
											   23698.0 => Some("GuildDirectoryStore"),
											   253873.0 => Some("ForumChannelAdminOnboardingGuideStore"),
											   635448.0 => Some("GuildAutomodMessageStore"),
											   224244.0 => Some("GuildRecommendationsStore"),
											   // 827449.0 => Some("GuildBoostingProgressBarPersistedStore"),
											   // 827449.0 => Some("ChannelListUnreadsStore"),
											   443785.0 => Some("ConnectedVoiceUser"),
											   394471.0 => Some("ViewHistoryStore"),
											   7564.0 => Some("SortedGuildStore"),
											   618451.0 => Some("MessageRequestPreviewStore"),
											   729216.0 => Some("UploadStore"),
											   694938.0 => Some("SoundboardFavoriteStore"),
											   61114.0 => Some("SoundboardStore"),
											   107025.0 => Some("ThreadMemberListStore"),
											   525709.0 => Some("TutorialIndicatorStore"),
											   517879.0 => Some("CallTiles"), // CallTile & CallTileOverlay
											   836194.0 => Some("VoiceChannelEffectsPersistedStore"),
											   704427.0 => Some("VoiceChannelEffectsStore"),
											   94181.0 => Some("WelcomeScreenStore"),
											   406010.0 => Some("ApplicationStreamPreviewStore"),
											   182376.0 => Some("CallChatToastsStore"),
											   577088.0 => Some("ChannelFollowerStatsStore"),
											   280671.0 => Some("ExpandedGuildFolderStore"),
											   945505.0 => Some("LobbyVoiceStateStore"),
											   520134.0 => Some("PrivateChannelReadStateStore"),
											   19710.0 => Some("PrivateChannelRecipientsInviteStore"),
											   24397.0 => Some("RegionStore"),
											   273192.0 => Some("SpellcheckStore"),
											   86111.0 => Some("NotificationStore"),
											   143765.0 => Some("ApplicationStatisticsStore"),
											   909797.0 => Some("NowPlayingStore"),
											   886664.0 => Some("ElementsContext"),
											   370405.0 => Some("HelmetStuff"), // HelmetProvider & HelmetDispatcher & Helmet
											   535666.0 => Some("GeneratorFunction"),
											   750043.0 => Some("PermissionVADStore"),
											   489992.0 => Some("HeadingLevelContext"),
											   663353.0 => Some("DomainMigrationStore"),
											   730189.0 => Some("AccessibilityStore"),
											   623899.0 => Some("EmbeddedActivitiesStore"),
											   820294.0 => Some("ApplicationCommandAutocompleteStore"),
											   200534.0 => Some("ApplicationCommandFrecencyStore"),
											   408247.0 => Some("ApplicationCommandStore"),
											   617668.0 => Some("LoginRequiredActionStore"),
											   390980.0 => Some("BlockedDomainStore"),
											   337921.0 => Some("BuildOverrideStore"),
											   67874.0 => Some("ChannelRTCStore"),
											   537204.0 => Some("GatedChannelStore"),
											   495798.0 => Some("ChannelHighlightsStore"),
											   896257.0 => Some("AppColorStore"),
											   760524.0 => Some("DevToolsSettingsStore"),
											   562717.0 => Some("TopEmojiStore"),
											   222419.0 => Some("ExperimentAndAuthInviteStore"), // AuthInviteStore & ExperimentStore
											   987762.0 => Some("FavoriteStore"),
											   941361.0 => Some("ForumActivePostStore"),
											   829568.0 => Some("ForumPostMessagesStore"),
											   430923.0 => Some("GameConsoleStore"),
											   109247.0 => Some("LaunchableGameStore"),
											   402580.0 => Some("GuildFeedSeenStore"),
											   897193.0 => Some("GuildFeedStore"),
											   11229.0 => Some("ActiveChannelsStore"),
											   223173.0 => Some("GuildHomeFeedbackStore"),
											   407723.0 => Some("GuildHomeStore"),
											   448536.0 => Some("MemberVerificationFormStore"),
											   748737.0 => Some("UserGuildJoinRequestStore"),
											   836670.0 => Some("GuildOnboardingPromptsStore"),
											   853524.0 => Some("GuildOnboardingStore"),
											   653191.0 => Some("GuildRoleSubscriptionsStore"),
											   45451.0 => Some("SubscriptionRoleStore"),
											   613258.0 => Some("GuildScheduledEventStore"),
											   722792.0 => Some("GuildTemplateStore"),
											   453642.0 => Some("HotspotStore"),
											   33055.0 => Some("ImpersonateStore"),
											   619784.0 => Some("InteractionModalStore"),
											   630695.0 => Some("LurkingStore"),
											   35197.0 => Some("MessageRequestStore"),
											   47195.0 => Some("SpamMessageRequestStore"),
											   318007.0 => Some("MultiAccountStore"),
											   445119.0 => Some("NativePermissionStore"),
											   492421.0 => Some("NotificationCenterItemsStore"),
											   114193.0 => Some("PoggermodeSettingsStore"),
											   959154.0 => Some("PoggermodeStore"),
											   937155.0 => Some("PopoutWindowStore"),
											   803881.0 => Some("PromotionsStore"),
											   778667.0 => Some("ReferencedMessageStore"),
											   919870.0 => Some("SoundpackStore"),
											   94049.0 => Some("SpotifyProtocolStore"),
											   830260.0 => Some("SpotifyStore"),
											   820498.0 => Some("StageChannelParticipantStore"),
											   975906.0 => Some("StageChannelRoleStore"),
											   501887.0 => Some("StageChannelSelfRichPresenceStore"),
											   756328.0 => Some("StageInstanceStore"),
											   825989.0 => Some("StickerMessagePreviewStore"),
											   464216.0 => Some("StickersPersistedStore"),
											   876679.0 => Some("StickersStore"),
											   577028.0 => Some("ActiveJoinedThreadsStore"),
											   973381.0 => Some("ActiveThreadsStore"),
											   882154.0 => Some("ArchivedThreadsStore"),
											   668479.0 => Some("JoinedThreadsStore"),
											   320489.0 => Some("ThreadMembersStore"),
											   3056.0 => Some("ThreadMessageStore"),
											   36391.0 => Some("UserProfileStore"),
											   817513.0 => Some("LocaleStore"),
											   600155.0 => Some("SelectivelySyncedUserSettingsStore"),
											   80635.0 => Some("ThemeStore"),
											   661623.0 => Some("UnsyncedUserSettingsStore"),
											   730942.0 => Some("UserSettingsOverridesStore"),
											   537127.0 => Some("UserSettingsProtoStore"),
											   989822.0 => Some("VideoBackgroundStore"),
											   497802.0 => Some("ApplicationStreamingSettingsStore"),
											   18416.0 => Some("ApplicationStreamingStore"),
											   631134.0 => Some("AuthenticationStore"),
											   978812.0 => Some("BitRateStore"),
											   737949.0 => Some("BrowserHandoffStore"),
											   464623.0 => Some("CallStore"),
											   710348.0 => Some("CategoryCollapseStore"),
											   626242.0 => Some("CertifiedDeviceStore"),
											   915354.0 => Some("ChannelSectionStore"),
											   356004.0 => Some("ChannelStore"),
											   107248.0 => Some("ClientStateStore"),
											   950008.0 => Some("ConnectedAccountsStore"),
											   258698.0 => Some("ConnectedAppsStore"),
											   692410.0 => Some("ConsentStore"),
											   498377.0 => Some("DeveloperExperimentStore"),
											   528090.0 => Some("DeveloperOptionsStore"),
											   145072.0 => Some("DimensionStore"),
											   402124.0 => Some("DraftStore"),
											   392115.0 => Some("EmojiStore"),
											   202552.0 => Some("LegacyExperimentStore"),
											   358434.0 => Some("ExternalStreamingStore"),
											   367124.0 => Some("GameStore"),
											   172762.0 => Some("GatewayConnectionStore"),
											   152666.0 => Some("GuildAvailabilityStore"),
											   384995.0 => Some("GuildCategoryStore"),
											   1812.0 => Some("GuildChannelStore"),
											   841372.0 => Some("GuildDiscoveryStore"),
											   95350.0 => Some("GuildMemberCountStore"),
											   210854.0 => Some("GuildMemberRequesterStore"),
											   212218.0 => Some("GuildMemberStore"),
											   179468.0 => Some("GuildNSFWAgreeStore"),

											   // 653772.0 => Some("GuildStore"),
											   567403.0 => Some("GuildStore"), // 6/20/23
											   835279.0 => Some("GuildSubscriptionsStore"),
											   243256.0 => Some("GuildVerificationStore"),
											   839362.0 => Some("HookErrorStore"),
											   851797.0 => Some("I18nLoaderStore"),
											   978627.0 => Some("IdleStore"),
											   287452.0 => Some("InstantInviteStore"),
											   142583.0 => Some("InviteStore"),
											   212033.0 => Some("LayerStore"),
											   90354.0 => Some("LayoutStore"),
											   800539.0 => Some("LibraryApplicationStore"),
											   403872.0 => Some("LobbyStore"),
											   // 651972.0 => Some("FirstPartyRichPresenceStore"),
											   // 651972.0 => Some("LocalActivityStore"),
											   934714.0 => Some("MediaEngineStore"),
											   171447.0 => Some("MessageStore"),
											   112187.0 => Some("NetworkStore"),
											   765515.0 => Some("NotificationSettingsStore"),
											   271981.0 => Some("PermissionSpeakStore"),
											   940712.0 => Some("PermissionStore"),
											   962564.0 => Some("PresenceStore"),
											   733285.0 => Some("RTCConnectionStore"),
											   337053.0 => Some("RTCDebugStore"),
											   535247.0 => Some("RTCRegionStore"),
											   718375.0 => Some("ReadStateStore"),
											   105405.0 => Some("RelationshipStore"),
											   73462.0 => Some("RunningGameStore"),
											   759194.0 => Some("SearchStore"),
											   379822.0 => Some("SelectedChannelStore"),
											   971738.0 => Some("SelectedGuildStore"),
											   979662.0 => Some("SelfPresenceStore"),
											   963886.0 => Some("SessionsStore"),
											   429753.0 => Some("SlowmodeStore"),
											   784238.0 => Some("SortedGuildStore"),
											   248604.0 => Some("SpeakingStore"),
											   74922.0 => Some("StreamRTCConnectionStore"),
											   893321.0 => Some("StreamerModeStore"),
											   717051.0 => Some("SystemAnalyticsStore"),
											   172701.0 => Some("UploadAttachmentStore"),
											   390504.0 => Some("UserGuildSettingsStore"),
											   859023.0 => Some("UserStore"),
											   406092.0 => Some("VideoQualityModeStore"),
											   569395.0 => Some("VideoStreamStore"),
											   882687.0 => Some("VoiceStateStore"),
											   378564.0 => Some("BillingInfoStore"),
											   946849.0 => Some("BraintreeStore"),
											   707955.0 => Some("PaymentSourceStore"),
											   916957.0 => Some("SubscriptionPlanStore"),
											   720897.0 => Some("SubscriptionStore"),
											   277499.0 => Some("LibraryApplicationStatisticsStore"),
											   133840.0 => Some("ApplicationBuildStore"),
											   218786.0 => Some("ApplicationViewStore"),
											   922877.0 => Some("EntitlementStore"),
											   512238.0 => Some("SKUStore"),
											   331792.0 => Some("TestModeStore"),
											   343435.0 => Some("OverlayRunningGameStore"),
											   977449.0 => Some("GameLibraryViewStore"),
											   703863.0 => Some("PrivateChannelSortStore"),
											   645897.0 => Some("SortedVoiceStateStore"),
											   766243.0 => Some("ContextMenuStore"),
											   680673.0 => Some("DispatchApplicationLaunchSetupStore"),
											   134734.0 => Some("DispatchApplicationStore"),
											   937689.0 => Some("DispatchManagerStore"),
											   664252.0 => Some("InstallationManagerStore"),
											   931439.0 => Some("KeybindsStore"),
											   870.0 => Some("OverlayBridgeStore"),
											   300327.0 => Some("OverlayStore"),
											   426217.0 => Some("WindowStore"),
											   206264.0 => Some("InstanceIdStore"),
											   506884.0 => Some("AnalyticsTrackingStore"),
											   436267.0 => Some("VideoSpeakerStore"),
											   // 361560.0 => Some("MobileWebSidebarStore"),
											   // 361560.0 => Some("ConnectedDeviceStore"),
											   // 361560.0 => Some("IncomingCallStore"),
											   // 361560.0 => Some("LiveChannelNoticesStore"),
											   // 361560.0 => Some("GuildTemplateTooltipStore"),
											   // 361560.0 => Some("EnablePublicGuildUpsellNoticeStore"),
											   // 361560.0 => Some("GuildBoostingGracePeriodNoticeStore"),
											   // 361560.0 => Some("GuildMFAWarningStore"),
											   // 361560.0 => Some("MaxMemberCountChannelNoticeStore"),
											   // 361560.0 => Some("FriendSuggestionStore"),
											   // 361560.0 => Some("NowPlayingViewStore"),
											   // 361560.0 => Some("FriendsStore"),
											   // 361560.0 => Some("NitroductionSessionStore"),
											   // 361560.0 => Some("ChannelSKUStore"),
											   // 361560.0 => Some("CallIdleStore"),
											   // 361560.0 => Some("UserAchievementStore"),
											   // 361560.0 => Some("ForumPostRecentMessageStore"),
											   // 361560.0 => Some("HighlightsTestStore"),
											   // 361560.0 => Some("GuildProgressStore"),
											   // 361560.0 => Some("ChannelMessagePreviewStore"),
											   // 361560.0 => Some("ActivityTrackingStore"),
											   // 361560.0 => Some("GuildAffinitiesStore"),
											   // 361560.0 => Some("GuildExperimentStore"),
											   909359.0 => Some("PaymentStore"),
											   662912.0 => Some("StreamingCapabilitiesStore"),
											   276546.0 => Some("GuildIdentitySettingsStore"),
											   639472.0 => Some("NewUserStore"),
											   614503.0 => Some("PhoneStore"),
											   667519.0 => Some("PoggermodeAchievementStore"),
											   852787.0 => Some("EmailSettingsStore"),
											   969246.0 => Some("AuthStores"), // WebAuthnStore & AuthSessionsStore
											   635395.0 => Some("CacheStore"),
											   695489.0 => Some("ChannelSettingsIntegrationsStore"),
											   201055.0 => Some("ChannelSettingsPermissionsStore"),
											   763696.0 => Some("ChannelSettingsStore"),
											   262941.0 => Some("HypeSquadStore"),
											   535583.0 => Some("RTCConnectionStore"),
											   151557.0 => Some("PictureInPictureStore"),
						*/
						_ => None,
					};

					if let Some(new_name) = mod_name {
						add_to_rename_self!(self, "require", to_rename, new_name);
					}
				}
				_ => {}
			},

			// ex. `var assert_default = require.n(assert)`
			VarDeclarator {
				name: Pat::Ident(to_rename),
				init: Option::Some(box Expr::Call(CallExpr {
					callee: Callee::Expr(box Expr::Member(MemberExpr {
						obj: box Expr::Ident(callee_obj),     // require
						prop: MemberProp::Ident(callee_prop), // n
						..
					})),
					args,
					..
				})),
				..
			} if self.ids.len() == 3 && callee_obj.to_id() == self.ids[2] && args.len() == 1 && ident_eq!(callee_prop, "n") => match &mut args[..] {
				[ExprOrSpread {
					expr: box Expr::Ident(import),
					spread: Option::None,
				}] => {
					if let Some(import_rename) = self.rename.get(&import.to_id()) {
						let new_name = &JsWord::from(format!("{}_default", import_rename));
						add_to_rename_self!(self, "require-n", to_rename, new_name);
					}
				}
				_ => {}
			},
			_ => {}
		}
	}

	fn visit_mut_fn_decl(&mut self, e: &mut FnDecl) {
		e.visit_mut_children_with(self);

		self.handle_fn_decl(e);
	}
}
