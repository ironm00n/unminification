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

			// ex. `var React = require("667294")`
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

						"893346" => Some("Dispatcher"),
						"913144" => Some("DispatcherInstance"),

						/* Anything with a `displayName` set to a string literal */
						"129334" => Some("GeneratorFunction"),
						"495912" => Some("PressResponderContext"),
						"569808" => Some("GuildTemplateStore"),
						"880731" => Some("PoggermodeSettingsStore"),
						"943551" => Some("PoggermodeStore"),
						"401848" => Some("SlowmodeStore"),
						"540692" => Some("ReferralTrialStore"),
						"340412" => Some("UserOfferStore"),
						"807345" => Some("PromotionsStore"),
						"350522" => Some("ConsentStore"),
						"692171" => Some("BurstReactionStore"),
						"870346" => Some("PopoutWindowStore"),
						"26092" => Some("UserSettingsModalStore"),
						"246598" => Some("ApplicationCommandAutocompleteStore"),
						"383018" => Some("ApplicationCommandStore"),
						"430475" => Some("ForumPostMessagesStore"),
						"994810" => Some("ForumSearchStore"),
						"821343" => Some("ArchivedThreadsStore"),
						"800843" => Some("ThreadMembersStore"),
						"610730" => Some("ThreadMessageStore"),
						"10802" => Some("GuildSubscriptionsStore"),
						"505507" => Some("LayoutStore"),
						"901165" => Some("OverlayStore"),
						"383173" => Some("ExpandedGuildFolderStore"),
						// "703809" => Some("HelmetProvider"),
						// "703809" => Some("HelmetDispatcher"),
						// "703809" => Some("Helmet"),
						"625634" => Some("GuildBoostSlotStore"),
						"289732" => Some("ActivityShelfStore"),
						"555179" => Some("NoteStore"),
						"953998" => Some("ActivityLauncherStore"),
						"84460" => Some("DeveloperActivityShelfStore"),
						"191225" => Some("EmbeddedActivitiesStore"),
						"349503" => Some("ApplicationDirectoryApplicationsStore"),
						"352266" => Some("BlockedDomainStore"),
						"288206" => Some("ClientStateStore"),
						"191145" => Some("ChannelRTCStore"),
						"676574" => Some("DevToolsDevSettingsStore"),
						"574933" => Some("SearchMessageStore"),
						"619443" => Some("GatewayConnectionStore"),
						"526253" => Some("MemberVerificationFormStore"),
						"398604" => Some("GuildScheduledEventStore"),
						"288518" => Some("MessageRequestStore"),
						"486503" => Some("SpamMessageRequestStore"),
						"136511" => Some("NotificationCenterItemsStore"),
						"140596" => Some("PrivateChannelIntegrationStore"),
						"256572" => Some("ReferencedMessageStore"),
						"925880" => Some("FirstPartyRichPresenceStore"),
						"155815" => Some("SpotifyProtocolStore"),
						"662285" => Some("SpotifyStore"),
						"488464" => Some("StageChannelParticipantStore"),
						"325861" => Some("StageChannelRoleStore"),
						"77173" => Some("StageChannelSelfRichPresenceStore"),
						"328511" => Some("StickerMessagePreviewStore"),
						"364685" => Some("StickersStore"),
						"689275" => Some("ActiveThreadsStore"),
						"268491" => Some("ApplicationStreamingSettingsStore"),
						"373469" => Some("ApplicationStreamingStore"),
						"950104" => Some("CallStore"),
						"982108" => Some("ChannelSectionStore"),
						"47319" => Some("ConnectedAccountsStore"),
						"162805" => Some("DimensionStore"),
						"474643" => Some("DraftStore"),
						"848872" => Some("ExternalStreamingStore"),
						"124948" => Some("GuildMemberRequesterStore"),
						"247013" => Some("GuildNSFWAgreeStore"),
						"870879" => Some("VideoBackgroundStore"),
						"88093" => Some("GuildVerificationStore"),
						"603699" => Some("IdleStore"),
						"330154" => Some("InstantInviteStore"),
						"260320" => Some("LobbyStore"),
						"52028" => Some("LocalActivityStore"),
						"569983" => Some("MaskedLinkStore"),
						"377253" => Some("MessageStore"),
						"353365" => Some("PremiumPaymentModalStore"),
						"660478" => Some("ReadStateStore"),
						"744983" => Some("SearchStore"),
						"101125" => Some("SelfPresenceStore"),
						"280168" => Some("SpeakingStore"),
						"205817" => Some("StreamRTCConnectionStore"),
						"417021" => Some("SystemAnalyticsStore"),
						"585722" => Some("UploadAttachmentStore"),
						"555035" => Some("VideoStreamStore"),
						"167726" => Some("TestModeStore"),
						"703370" => Some("OverlayRunningGameStore"),
						"860285" => Some("LaunchableGameStore"),
						"577427" => Some("ApplicationViewStore"),
						"946749" => Some("GameLibraryViewStore"),
						// "41092" => Some("ElementsContext"),
						// "41092" => Some("CartElementContext"),
						"778588" => Some("LayerStore"),
						"473591" => Some("ClydeStore"),
						"853987" => Some("CollectiblesCategoryStore"),
						"790618" => Some("UserSettingsAccountStore"),
						"116460" => Some("QuickSwitcherStore"),
						"319781" => Some("FrecencyStore"),
						"385976" => Some("EmojiStore"),
						"802461" => Some("EmojiCaptionsStore"),
						"26430" => Some("TopEmojiStore"),
						"256941" => Some("SubscriptionRoleStore"),
						"166465" => Some("InventoryStore"),
						"900938" => Some("GuildSettingsStore"),
						"342564" => Some("ApplicationCommandFrecencyStore"),
						"988721" => Some("ApplicationCommandIndexStore"),
						"216193" => Some("ApplicationCommandRegistryStore"),
						"166004" => Some("ApplicationCommandSearchStore"),
						"605393" => Some("ApplicationFrecencyStore"),
						"670902" => Some("ForumActivePostStore"),
						"685841" => Some("PendingReplyStore"),
						"971427" => Some("ApplicationStoreUserSettingsStore"),
						"148813" => Some("CloudSyncStore"),
						"489740" => Some("BuildOverrideStore"),
						"845962" => Some("ProfileEffectStore"),
						"713135" => Some("UserProfileStore"),
						"32346" => Some("HangStatusStore"),
						"824563" => Some("PresenceStore"),
						"426497" => Some("CollectiblesPersistedStore"),
						"775416" => Some("CollectiblesPurchaseStore"),
						"216719" => Some("CollectiblesShopStore"),
						"19766" => Some("ChannelMemberStore"),
						"479952" => Some("ApplicationSubscriptionChannelNoticeStore"),
						"186211" => Some("ApplicationSubscriptionStore"),
						"523591" => Some("BrowserCheckoutStateStore"),
						"926223" => Some("NewPaymentSourceStore"),
						"758764" => Some("PaymentAuthenticationStore"),
						"467292" => Some("PurchaseTokenAuthStore"),
						"437712" => Some("EntitlementStore"),
						"622839" => Some("SKUPaymentModalStore"),
						"401690" => Some("ActiveJoinedThreadsStore"),
						"245997" => Some("GuildCategoryStore"),
						"698041" => Some("StoreListingStore"),
						"235004" => Some("SoundboardStore"),
						"824986" => Some("PremiumTutorialStore"),
						"469607" => Some("SoundboardEventStore"),
						"227602" => Some("KeybindsStore"),
						"82230" => Some("VoiceChannelEffectsPersistedStore"),
						"568088" => Some("VoiceChannelEffectsStore"),
						"860957" => Some("OverlayBridgeStore"),
						"831109" => Some("ApplicationDirectoryCategoriesStore"),
						"856894" => Some("ApplicationDirectorySearchStore"),
						"388647" => Some("ApplicationDirectorySimilarApplicationsStore"),
						"506061" => Some("MyGuildApplicationsStore"),
						"863636" => Some("GuildOnboardingPromptsStore"),
						"860226" => Some("HeadingLevelContext"),
						"206230" => Some("AccessibilityStore"),
						"737292" => Some("SelectivelySyncedUserSettingsStore"),
						"186709" => Some("UserSettingsOverridesStore"),
						"615582" => Some("AnalyticsTrackingStore"),
						"299285" => Some("ApplicationStore"),
						"386045" => Some("ClipsStore"),
						"650033" => Some("DevToolsDesignTogglesStore"),
						"76393" => Some("GameConsoleStore"),
						"982527" => Some("UserGuildJoinRequestStore"),
						"581892" => Some("NativePermissionStore"),
						"366679" => Some("BitRateStore"),
						"533222" => Some("CertifiedDeviceStore"),
						"86878" => Some("ConnectedAppsStore"),
						"368694" => Some("DeveloperExperimentStore"),
						"546463" => Some("GameStore"),
						"855867" => Some("HookErrorStore"),
						"560733" => Some("InstanceIdStore"),
						"686470" => Some("LibraryApplicationStore"),
						"42887" => Some("MediaEngineStore"),
						"985365" => Some("NetworkStore"),
						"945956" => Some("RTCConnectionStore"),
						"661919" => Some("RTCDebugStore"),
						"590401" => Some("RTCRegionStore"),
						"568307" => Some("RunningGameStore"),
						"18494" => Some("SelectedChannelStore"),
						"162771" => Some("SelectedGuildStore"),
						"235660" => Some("SessionsStore"),
						"123647" => Some("VideoQualityModeStore"),
						"800762" => Some("VoiceStateStore"),
						"677225" => Some("ApplicationBuildStore"),
						"552712" => Some("SKUStore"),
						"316133" => Some("SortedVoiceStateStore"),
						"316661" => Some("DispatchApplicationLaunchSetupStore"),
						"535974" => Some("DispatchApplicationStore"),
						"352326" => Some("DispatchManagerStore"),
						"98328" => Some("InstallationManagerStore"),
						"178406" => Some("MemberSafetyStore"),
						"870691" => Some("CategoryCollapseStore"),
						"185014" => Some("GuildFeedStore"),
						"424562" => Some("GuildIdentitySettingsStore"),
						"36402" => Some("GuildRoleMemberCountStore"),
						"269596" => Some("HotspotStore"),
						"809810" => Some("InteractionStore"),
						"676572" => Some("UserPremiumLikelihoodStore"),
						"865372" => Some("StickersPersistedStore"),
						"194051" => Some("BroadcastingStore"),
						"274438" => Some("StageMusicStore"),
						"915639" => Some("LocaleStore"),
						"787910" => Some("I18nLoaderStore"),
						"675305" => Some("GuildOnboardingMemberActionStore"),
						"645600" => Some("GuildFeedSeenStore"),
						"848415" => Some("AssistantStore"),
						"519820" => Some("AuthInviteStore"),
						"203288" => Some("GatedChannelStore"),
						"714657" => Some("ClientThemesBackgroundStore"),
						"916523" => Some("DevToolsDesignTogglesStore"),
						"989691" => Some("DismissibleContentFrameworkStore"),
						"789563" => Some("ExperimentStore"),
						"379881" => Some("FavoriteStore"),
						"471706" => Some("GuildOnboardingStore"),
						"698882" => Some("GuildOnboardingHomeSettingsStore"),
						"648825" => Some("GuildRoleSubscriptionsStore"),
						"38654" => Some("ImpersonateStore"),
						"267567" => Some("LurkingStore"),
						"834052" => Some("StageInstanceStore"),
						"755624" => Some("JoinedThreadsStore"),
						"161778" => Some("ThemeStore"),
						"168973" => Some("UnsyncedUserSettingsStore"),
						"271938" => Some("AuthenticationStore"),
						"72177" => Some("BrowserHandoffStore"),
						"42203" => Some("ChannelStore"),
						"313915" => Some("DeveloperOptionsStore"),
						"760190" => Some("LegacyExperimentStore"),
						"341542" => Some("GuildAvailabilityStore"),
						"923959" => Some("GuildChannelStore"),
						"926787" => Some("GuildDiscoveryStore"),
						"525065" => Some("GuildMemberCountStore"),
						"26989" => Some("GuildMemberStore"),
						"305961" => Some("GuildStore"),
						"957255" => Some("PermissionStore"),
						"27618" => Some("RelationshipStore"),
						"677099" => Some("SortedGuildStore"),
						"102985" => Some("StreamerModeStore"),
						"282109" => Some("UserGuildSettingsStore"),
						"697218" => Some("UserStore"),
						"160299" => Some("BillingInfoStore"),
						"40597" => Some("BraintreeStore"),
						"357957" => Some("PaymentSourceStore"),
						"10514" => Some("SubscriptionPlanStore"),
						"521012" => Some("SubscriptionStore"),
						"251013" => Some("LibraryApplicationStatisticsStore"),
						"144747" => Some("ContextMenuStore"),
						"584369" => Some("DevToolsSettingsStore"),
						"324261" => Some("ForumPostRecentMessageStore"),
						"520899" => Some("MessageRemindersStore"),
						"870696" => Some("SoundpackStore"),
						"385649" => Some("NotificationSettingsStore"),
						"476640" => Some("VideoSpeakerStore"),
						"805199" => Some("AppIconPersistedStoreState"),
						"56676" => Some("LoginRequiredActionStore"),
						"34966" => Some("ChangelogStore"),
						"558130" => Some("ActiveChannelsStore"),
						"887446" => Some("GuildHomeStore"),
						"770032" => Some("MultiAccountStore"),
						"374363" => Some("UserSettingsProtoStore"),
						"337543" => Some("InviteStore"),
						"130473" => Some("PermissionSpeakStore"),
						"622785" => Some("PermissionVADStore"),
						"449501" => Some("PictureInPictureStore"),
						"471671" => Some("WindowStore"),
						"476108" => Some("DefaultRouteStore"),
						"562368" => Some("GuildRoleConnectionEligibilityStore"),
						"678916" => Some("AgeGateStore"),
						"207273" => Some("ChannelStatusStore"),
						"382981" => Some("GuildRoleConnectionsConfigurationStore"),
						"213307" => Some("DiscoverGuildsStore"),
						"90490" => Some("GuildJoinRequestStoreV2"),
						"692541" => Some("GuildSettingsAnalyticsStore"),
						"287103" => Some("GuildSettingsAuditLogStore"),
						"816880" => Some("GuildSettingsEmojiStore"),
						"531493" => Some("GuildSettingsRolesStore"),
						"355665" => Some("GuildSettingsVanityURLStore"),
						"642807" => Some("GuildSettingsOnboardingHomeSettingsStore"),
						"397947" => Some("GuildSettingsOnboardingStore"),
						"353830" => Some("GuildSettingsSafetyStore"),
						"789123" => Some("GuildSettingsTemplateMetadataStore_"),
						"478964" => Some("WelcomeScreenSettingsStore"),
						"843823" => Some("UserAffinitiesStore"),
						"287850" => Some("PrivateChannelSortStore"),
						"636417" => Some("SpamMessageAcceptStore"),
						"86415" => Some("GuildOnboardingHomeNavigationStore"),
						"631360" => Some("LurkerModePopoutStore"),
						"275318" => Some("MediaPostSharePromptStore"),
						"83722" => Some("MessageRequestPreviewStore"),
						"612246" => Some("TutorialIndicatorStore"),
						"935692" => Some("ChannelFollowerStatsStore"),
						"462495" => Some("UploadStore"),
						"952943" => Some("GuildSettingsIntegrationsStore"),
						"683830" => Some("IntegrationPermissionStore"),
						"677114" => Some("ApplicationBranchStore"),
						"75766" => Some("DiscoverGuildChecklistStore"),
						"868246" => Some("GuildDiscoveryCategoryStore"),
						"15639" => Some("CommandsMigrationStore"),
						"735201" => Some("AppliedGuildBoostStore"),
						"45894" => Some("WebhooksStore"),
						"15935" => Some("BurstReactionEffectsStore"),
						"486996" => Some("MessageReactionsStore"),
						"419501" => Some("ForumPostUnreadCountStore"),
						"191542" => Some("TypingStore"),
						"330387" => Some("UserRequiredActionStore"),
						"431934" => Some("UpcomingEventNoticesStore"),
						"208620" => Some("CodedLinkNativeAppStateStore"),
						"893552" => Some("HubEmailVerificationStore"),
						"527441" => Some("NewUserStore"),
						"123561" => Some("ChannelListStore"),
						"470055" => Some("InteractionModalStore"),
						"524094" => Some("LocalInteractionComponentStateStore"),
						"646356" => Some("SafetyHubStore"),
						"619259" => Some("GuildAutomodMessageStore"),
						"767960" => Some("StreamingCapabilitiesStore"),
						"925758" => Some("GamePartyStore"),
						"169602" => Some("LobbyVoiceStateStore"),
						"218484" => Some("InviteModalStore"),
						"223817" => Some("GuildBoostingProgressBarPersistedStore"),
						"444497" => Some("GuildRecommendationsStore"),
						"268760" => Some("ChannelListUnreadsStore"),
						"336376" => Some("PrivateChannelReadStateStore"),
						"402088" => Some("ViewHistoryStore"),
						"189857" => Some("NotificationStore"),
						"398570" => Some("AnalyticsLogStore"),
						"653274" => Some("GuildSettingsDefaultChannelsStore"),
						"136278" => Some("GuildSettingsOnboardingPromptsStore"),
						"889293" => Some("CreatorMonetizationMarketingStore"),
						"180273" => Some("DropsStore"),
						"204116" => Some("NotificationCenterStore"),
						"104032" => Some("SubscriptionRemindersStore"),
						"143573" => Some("ProxyBlockStore"),
						"138217" => Some("RecentMentionsStore"),
						"250404" => Some("AuthorizedAppsStore"),
						"236717" => Some("AutoUpdateStore"),
						"320268" => Some("DetectedOffPlatformPremiumPerksStore"),
						"669280" => Some("PremiumPromoStore"),
						"712611" => Some("SearchAutocompleteStore"),
						"262768" => Some("MaintenanceStore"),
						"381684" => Some("SurveyStore"),
						"189459" => Some("DispatchApplicationErrorStore"),
						"600133" => Some("NoticeStore"),
						"670535" => Some("CreatorMonetizationStore"),
						"565559" => Some("GuildProductsStore"),
						"784736" => Some("EULAStore"),
						"497753" => Some("ActivityInviteModalStore"),
						"952451" => Some("GuildReadStateStore"),
						"478025" => Some("ActivityInviteEducationStore"),
						"650893" => Some("MFAStore"),
						"426969" => Some("AppLauncherStore"),
						"829290" => Some("PTOStore"),
						"318981" => Some("IntegrationQueryStore"),
						"769264" => Some("SpellcheckStore"),
						"1017" => Some("NowPlayingStore"),
						"71010" => Some("ApplicationStatisticsStore"),
						"70723" => Some("PremiumTutorialSessionStore"),
						"323137" => Some("ChannelListVoiceCategoryStore"),
						"364281" => Some("FavoritesSuggestionStore"),
						"797694" => Some("RecentlyActiveCollapseStore"),
						"15684" => Some("NewChannelsStore"),
						"816092" => Some("CollapsedVoiceChannelStore"),
						"736880" => Some("GuildRoleSubscriptionTierTemplatesStore"),
						"59811" => Some("WelcomeScreenStore"),
						"962199" => Some("EventDirectoryStore"),
						"757414" => Some("GuildPopoutStore"),
						"2581" => Some("PomeloStore"),
						"510849" => Some("GIFPickerViewStore"),
						"705955" => Some("InviteSuggestionsStore"),
						"850642" => Some("ChannelFollowingPublishBumpStore"),
						"921387" => Some("MediaPostEmbedStore"),
						"836417" => Some("EditMessageStore"),
						"290877" => Some("ApplicationStoreSettingsStore"),
						"613387" => Some("SendMessageOptionsStore"),
						"981957" => Some("TTSStore"),
						"120873" => Some("QRCodeSvg"),
						"82697" => Some("QRCode"),
						"492114" => Some("ChannelSettingsStore"),
						"992204" => Some("ActivitiesWhatsNewStore"),
						"809310" => Some("CacheStore"),
						"449004" => Some("FriendSuggestionStore"),
						"954732" => Some("GameInviteStore"),
						"720102" => Some("HighlightsTestStore"),
						"665274" => Some("GuildProgressStore"),
						"824650" => Some("LiveChannelNoticesStore"),
						"518953" => Some("GuildTemplateTooltipStore"),
						"628805" => Some("MobileWebSidebarStore"),
						"822825" => Some("FamilyCenterStore"),
						"429464" => Some("PoggermodeAchievementStore"),
						"691818" => Some("PerksRelevanceStore"),
						"226511" => Some("EnablePublicGuildUpsellNoticeStore"),
						"521128" => Some("EmailSettingsStore"),
						"453515" => Some("ActivityTrackingStore"),
						"2105" => Some("ChannelSKUStore"),
						"161810" => Some("ChannelSettingsIntegrationsStore"),
						"901998" => Some("ChannelSettingsPermissionsStore"),
						"113605" => Some("ConnectedDeviceStore"),
						"555826" => Some("GuildAffinitiesStore"),
						"353802" => Some("HypeSquadStore"),
						"216391" => Some("RTCConnectionStore"),
						"367530" => Some("UserAchievementStore"),
						"779671" => Some("GuildBoostingNoticeStore"),
						"833781" => Some("GuildBoostingGracePeriodNoticeStore"),
						"8452" => Some("GuildBoostingNoticeStore"),
						"572182" => Some("GuildMFAWarningStore"),
						"433973" => Some("GuildOnboardingUpsellNoticeStore"),
						"150057" => Some("HubLinkNoticeStore"),
						"141162" => Some("InviteNoticeStore"),
						"201952" => Some("MaxMemberCountChannelNoticeStore"),
						"545429" => Some("FriendsStore"),
						"392453" => Some("NowPlayingViewStore"),
						"31957" => Some("IncomingCallStore"),
						"762993" => Some("SoundboardOverlayStore"),
						"786770" => Some("OverlayNotificationsStore"),
						"783419" => Some("OverlayRTCConnectionStore"),
						"386876" => Some("PaymentStore"),
						"295583" => Some("AdyenStore"),
						"575226" => Some("NewlyAddedEmojiStore"),
						"54346" => Some("GuildIncidentsStore"),
						"607620" => Some("GuildExperimentStore"),
						"791823" => Some("ApplicationStoreLocationStore"),
						"330338" => Some("AppViewStore"),
						"685911" => Some("GuildHomeFeedbackStore"),
						"546206" => Some("CallscopeStore"),
						"393467" => Some("GuildDirectorySearchStore"),
						"209397" => Some("GuildDirectoryStore"),
						"526812" => Some("ForumChannelAdminOnboardingGuideStore"),
						"204743" => Some("GuildPromptsStore"),
						"884155" => Some("ConnectedVoiceUser"),
						"508229" => Some("ChannelPinsStore"),
						"242260" => Some("SharedCanvasStore"),
						"593752" => Some("ThreadMemberListStore"),
						// "679243" => Some("CallTile"),
						// "679243" => Some("CallTileOverlay"),
						"410348" => Some("ApplicationStreamPreviewStore"),
						"712234" => Some("CallChatToastsStore"),
						"501090" => Some("PrivateChannelRecipientsInviteStore"),
						"402904" => Some("RegionStore"),
						"55411" => Some("GiftCodeStore"),
						"25033" => Some("PhoneStore"),
						"797175" => Some("AuthSessionsStore"),
						"610109" => Some("RTCSpeedTestStore"),
						"52408" => Some("WebAuthnStore"),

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
						776319.0 => Some("ClipboardUtils"),*/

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
