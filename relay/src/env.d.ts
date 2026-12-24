declare namespace Cloudflare {
  interface Env {
    GROUPS: DurableObjectNamespace<import("hanji-relay/group").Group>;
    ROOMS: DurableObjectNamespace<import("hanji-relay/room").Room>;
    ENTRANCES: DurableObjectNamespace<import("hanji-relay/entrance").Entrance>;
    LISTED_GROUPS: string[];
    SIGN_IN?: string;
  }
}
