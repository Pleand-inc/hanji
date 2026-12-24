declare namespace Cloudflare {
  interface Env {
    FOUNDERS: import("hanji-relay/tests/founders").WrittenFounder[];
    CASES_OF_MEMBERS: string;
    CASES_OF_SIGNATURES: string;
  }
}
