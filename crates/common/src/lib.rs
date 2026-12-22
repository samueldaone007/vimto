//! Shared primitives, wire types, and protocol constants for Vimto.
//!
//! This crate has no dependencies on other workspace crates and defines the
//! `snake_case` JSON DTOs shared by `server/api` and domain crates.

pub mod auth;
pub mod call;
pub mod community;
pub mod direct;
pub mod friends;
pub mod message;
pub mod protocol;
pub mod push;
pub mod user;
pub mod voice;

/// Version of the Vimto client/server protocol.
pub const PROTOCOL_VERSION: u16 = 1;

pub use auth::{
    LoginRequest, LogoutRequest, RefreshRequest, RegisterRequest, TokenResponse, UserResponse,
    WsTicketResponse,
};
pub use call::{Call, CallEndReason, CallMedia, CallResponse, CallState, StartCallRequest};
pub use community::{
    Channel, ChannelKind, ChannelListResponse, ChannelResponse, Community, CommunityListResponse,
    CommunityMember, CommunityMemberListResponse, CommunityMemberResponse, CommunityResponse,
    CreateChannelRequest, CreateCommunityRequest, JoinCommunityRequest, Role, UpdateChannelRequest,
    UpdateCommunityRequest, UpdateMemberRoleRequest,
};
pub use direct::{
    DirectConversation, DirectConversationListResponse, DirectConversationResponse, DirectMessage,
    DirectMessageListResponse, DirectMessageResponse, DirectRead, DirectReadResponse,
    EditDirectMessageRequest, MarkDirectReadRequest, OpenDirectConversationRequest,
    SendDirectMessageRequest,
};
pub use friends::{
    BlockListResponse, FriendRequest, FriendRequestResponse, FriendRequestsResponse,
    FriendResponse, FriendsResponse, Friendship, SendFriendRequest, UserSearchResponse,
};
pub use message::{
    ChannelRead, ChannelReadResponse, EditMessageRequest, MarkReadRequest, Message,
    MessageListResponse, MessageResponse, SendMessageRequest,
};
pub use protocol::{
    CallAcceptedPayload, CallDeclinedPayload, CallEndedPayload, CallRingPayload,
    ChannelCreatedPayload, ChannelDeletedPayload, ChannelUpdatedPayload, CommunityDeletedPayload,
    CommunityMemberJoinedPayload, CommunityMemberRemovedPayload, CommunityMemberUpdatedPayload,
    CommunityUpdatedPayload, DmMessageCreatedPayload, DmMessageDeletedPayload,
    DmMessageUpdatedPayload, DmTypingStartPayload, DmTypingStartedPayload,
    FriendRequestCreatedPayload, FriendshipCreatedPayload, FriendshipRemovedPayload,
    MessageCreatedPayload, MessageDeletedPayload, MessageUpdatedPayload, PresenceStatus,
    PresenceUpdatedPayload, ReadyCommunity, ReadyPayload, ServerEvent, TypingStartPayload,
    TypingStartedPayload, VoiceStateUpdatedPayload, WsEnvelope,
};
pub use push::{
    PushConfigResponse, PushSubscriptionEnvelope, PushSubscriptionKeys, PushSubscriptionRequest,
    PushSubscriptionResponse, PushUnsubscribeRequest,
};
pub use user::{PublicUser, UpdateMeRequest};
pub use voice::{
    VoiceJoinRequest, VoiceJoinResponse, VoiceParticipant, VoiceParticipantsResponse, VoiceState,
};
