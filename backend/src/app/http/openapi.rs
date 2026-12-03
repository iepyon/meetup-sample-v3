use serde_json::{Map, Value, json};

use super::requests::rules::{
    BCRYPT_MAX_BYTES, CAPACITY_MAX, DESCRIPTION_MAX_CHARS, NAME_MAX_CHARS, PASSWORD_MIN_CHARS,
};
use crate::domain::account::EMAIL_MAX_CHARS;
use crate::domain::shared::Page;

use crate::domain::community::{CommunityCategory, CommunityVisibility, MemberRole, MemberStatus};
use crate::domain::event::{EventFormat, EventStatus};

// ============================================================
// OpenAPI ドキュメント（`/openapi.json`）と Swagger UI（`/docs`）
// ============================================================

fn error_ref() -> Value {
    json!({ "content": { "application/json": { "schema": { "$ref": "#/components/schemas/ErrorResponse" } } } })
}

fn resp(description: &str) -> Value {
    let mut v = error_ref();
    v["description"] = json!(description);
    v
}

fn id_param(name: &str) -> Value {
    json!({ "name": name, "in": "path", "required": true, "schema": { "type": "string", "format": "uuid" } })
}

fn page_params() -> Vec<Value> {
    vec![
        json!({ "name": "limit", "in": "query", "schema": { "type": "integer", "minimum": 0, "maximum": Page::MAX_LIMIT, "default": Page::DEFAULT_LIMIT } }),
        json!({ "name": "offset", "in": "query", "schema": { "type": "integer", "minimum": 0, "default": 0 } }),
    ]
}

fn json_body(schema: &str) -> Value {
    json!({ "required": true, "content": { "application/json": { "schema": { "$ref": format!("#/components/schemas/{schema}") } } } })
}

fn ok_json(description: &str, schema: &str) -> Value {
    json!({ "description": description, "content": { "application/json": { "schema": { "$ref": format!("#/components/schemas/{schema}") } } } })
}

pub fn document() -> Value {
    json!({
        "openapi": "3.0.3",
        "info": {
            "title": "Meetup Community Management API",
            "description": "Backend API for meetup community management",
            "version": "0.1.0"
        },
        "servers": [{ "url": "http://localhost:3000", "description": "Development server" }],
        "tags": [
            { "name": "Auth", "description": "Authentication" },
            { "name": "Communities", "description": "Community management" },
            { "name": "Members", "description": "Community member management" },
            { "name": "Events", "description": "Event management" },
            { "name": "System", "description": "System" }
        ],
        "components": {
            "securitySchemes": { "BearerAuth": { "type": "http", "scheme": "bearer", "bearerFormat": "JWT" } },
            "schemas": merge(&[common_schemas(), auth_schemas(), community_schemas(), member_schemas(), event_schemas()]),
        },
        "paths": merge(&[system_paths(), auth_paths(), community_paths(), member_paths(), event_paths()]),
    })
}

/// JSON オブジェクトを 1 つにまとめる（タグごとに分けたスキーマ・パスの結合用）
fn merge(parts: &[Value]) -> Value {
    let mut merged = Map::new();
    for part in parts {
        if let Value::Object(map) = part {
            merged.extend(map.clone());
        }
    }
    Value::Object(merged)
}

// ------------------------------------------------------------
// components.schemas（列挙値はドメインの列挙型から作り、二重定義しない）
// ------------------------------------------------------------

/// 共通（エラー応答）
fn common_schemas() -> Value {
    json!({
                "ErrorResponse": { "type": "object", "required": ["code", "message"],
                    "properties": { "code": { "type": "string", "example": "NOT_FOUND" }, "message": { "type": "string" } } }
    })
}

/// Auth
fn auth_schemas() -> Value {
    json!({
                "Account": { "type": "object", "required": ["id", "name", "email", "createdAt"],
                    "properties": { "id": { "type": "string", "format": "uuid" }, "name": { "type": "string" },
                        "email": { "type": "string", "format": "email" }, "createdAt": { "type": "string", "format": "date-time" } } },
                "AuthResponse": { "type": "object", "required": ["token", "account"],
                    "properties": { "token": { "type": "string" }, "account": { "$ref": "#/components/schemas/Account" } } },
                "RegisterRequest": { "type": "object", "required": ["name", "email", "password"],
                    "properties": { "name": { "type": "string", "minLength": 1, "maxLength": NAME_MAX_CHARS },
                        "email": { "type": "string", "format": "email", "maxLength": EMAIL_MAX_CHARS },
                        "password": { "type": "string", "minLength": PASSWORD_MIN_CHARS, "maxLength": BCRYPT_MAX_BYTES, "description": "8 文字以上、UTF-8 で 72 バイト以下" } } },
                "LoginRequest": { "type": "object", "required": ["email", "password"],
                    "properties": { "email": { "type": "string", "format": "email", "maxLength": EMAIL_MAX_CHARS }, "password": { "type": "string" } } }
    })
}

/// Communities
fn community_schemas() -> Value {
    json!({
                "Community": { "type": "object",
                    "required": ["id", "name", "description", "category", "visibility", "createdAt", "updatedAt"],
                    "properties": { "id": { "type": "string", "format": "uuid" }, "name": { "type": "string", "minLength": 1, "maxLength": NAME_MAX_CHARS },
                        "description": { "type": "string", "nullable": true, "maxLength": DESCRIPTION_MAX_CHARS },
                        "category": { "type": "string", "enum": CommunityCategory::ALL },
                        "visibility": { "type": "string", "enum": CommunityVisibility::ALL },
                        "createdAt": { "type": "string", "format": "date-time" }, "updatedAt": { "type": "string", "format": "date-time" } } },
                "CommunityResponse": { "type": "object", "properties": { "community": { "$ref": "#/components/schemas/Community" } } },
                "ListCommunitiesResponse": { "type": "object",
                    "properties": { "communities": { "type": "array", "items": { "$ref": "#/components/schemas/Community" } }, "total": { "type": "integer" } } },
                "CreateCommunityRequest": { "type": "object", "required": ["name", "category", "visibility"],
                    "properties": { "name": { "type": "string", "minLength": 1, "maxLength": NAME_MAX_CHARS },
                        "description": { "type": "string", "nullable": true, "maxLength": DESCRIPTION_MAX_CHARS },
                        "category": { "type": "string", "enum": CommunityCategory::ALL },
                        "visibility": { "type": "string", "enum": CommunityVisibility::ALL } } }
    })
}

/// Members
fn member_schemas() -> Value {
    json!({
                "MemberResponse": { "type": "object", "required": ["id", "communityId", "accountId", "role", "status", "createdAt"],
                    "properties": { "id": { "type": "string", "format": "uuid" }, "communityId": { "type": "string", "format": "uuid" },
                        "accountId": { "type": "string", "format": "uuid" },
                        "role": { "type": "string", "enum": MemberRole::ALL },
                        "status": { "type": "string", "enum": MemberStatus::ALL },
                        "createdAt": { "type": "string", "format": "date-time" } } },
                "MemberRead": { "type": "object", "required": ["id", "communityId", "accountName", "role", "status", "createdAt"],
                    "properties": { "id": { "type": "string", "format": "uuid" }, "communityId": { "type": "string", "format": "uuid" },
                        "accountId": { "type": "string", "format": "uuid", "description": "閲覧者が当該コミュニティの ACTIVE メンバーの場合のみ返る" },
                        "accountName": { "type": "string" },
                        "role": { "type": "string", "enum": MemberRole::ALL },
                        "status": { "type": "string", "enum": MemberStatus::ALL },
                        "createdAt": { "type": "string", "format": "date-time" } } },
                "MemberListResponse": { "type": "object",
                    "properties": { "members": { "type": "array", "items": { "$ref": "#/components/schemas/MemberRead" } }, "total": { "type": "integer" } } }
    })
}

/// Events
fn event_schemas() -> Value {
    json!({
                "Event": { "type": "object",
                    "properties": { "id": { "type": "string", "format": "uuid" }, "communityId": { "type": "string", "format": "uuid" },
                        "title": { "type": "string" }, "description": { "type": "string", "nullable": true },
                        "startsAt": { "type": "string", "format": "date-time" }, "endsAt": { "type": "string", "format": "date-time" },
                        "format": { "type": "string", "enum": EventFormat::ALL },
                        "capacity": { "type": "integer", "minimum": 1, "maximum": CAPACITY_MAX },
                        "status": { "type": "string", "enum": EventStatus::ALL },
                        "createdAt": { "type": "string", "format": "date-time" }, "updatedAt": { "type": "string", "format": "date-time" } } },
                "EventResponse": { "type": "object", "properties": { "event": { "$ref": "#/components/schemas/Event" } } },
                "ListCommunityEventsResponse": { "type": "object",
                    "properties": { "events": { "type": "array", "items": { "$ref": "#/components/schemas/Event" } }, "total": { "type": "integer" } } },
                "CreateEventRequest": { "type": "object", "required": ["title", "startsAt", "endsAt", "format", "capacity"],
                    "properties": { "title": { "type": "string", "minLength": 1, "maxLength": NAME_MAX_CHARS },
                        "description": { "type": "string", "nullable": true, "maxLength": DESCRIPTION_MAX_CHARS },
                        "startsAt": { "type": "string", "format": "date-time" }, "endsAt": { "type": "string", "format": "date-time" },
                        "format": { "type": "string", "enum": EventFormat::ALL },
                        "capacity": { "type": "integer", "minimum": 1, "maximum": CAPACITY_MAX } } }
    })
}

// ------------------------------------------------------------
// paths
// ------------------------------------------------------------

/// System
fn system_paths() -> Value {
    json!({
                "/health": { "get": { "tags": ["System"], "summary": "Health check",
                "responses": { "200": { "description": "Application is running" } } } }
    })
}

/// Auth
fn auth_paths() -> Value {
    let bearer = json!([{ "BearerAuth": [] }]);
    json!({
                "/auth/register": { "post": { "tags": ["Auth"], "summary": "アカウント登録",
                "requestBody": json_body("RegisterRequest"),
                "responses": { "201": ok_json("登録成功", "AuthResponse"), "400": resp("バリデーションエラー"), "415": resp("Content-Type が application/json でない"), "411": resp("Content-Length がない（chunked）"), "413": resp("ボディが 100KB を超える"), "409": resp("メールアドレス重複") } } },
            "/auth/login": { "post": { "tags": ["Auth"], "summary": "ログイン",
                "requestBody": json_body("LoginRequest"),
                "responses": { "200": ok_json("ログイン成功", "AuthResponse"), "400": resp("バリデーションエラー"), "415": resp("Content-Type が application/json でない"), "411": resp("Content-Length がない（chunked）"), "413": resp("ボディが 100KB を超える"), "401": resp("認証失敗") } } },
            "/auth/me": { "get": { "tags": ["Auth"], "summary": "現在のアカウント情報", "security": bearer,
                "responses": { "200": { "description": "取得成功" }, "401": resp("認証エラー"), "404": resp("アカウントなし") } } }
    })
}

/// Communities
fn community_paths() -> Value {
    let bearer = json!([{ "BearerAuth": [] }]);
    let mut list_communities_params = vec![
        json!({ "name": "category", "in": "query", "schema": { "type": "string", "enum": CommunityCategory::ALL } }),
        json!({ "name": "member", "in": "query", "schema": { "type": "string", "enum": ["me"] } }),
    ];
    list_communities_params.extend(page_params());
    json!({
                "/communities": {
                "post": { "tags": ["Communities"], "summary": "コミュニティを作成する", "security": bearer,
                    "requestBody": json_body("CreateCommunityRequest"),
                    "responses": { "201": ok_json("作成成功", "CommunityResponse"), "400": resp("バリデーションエラー"), "415": resp("Content-Type が application/json でない"), "411": resp("Content-Length がない（chunked）"), "413": resp("ボディが 100KB を超える"),
                        "401": resp("認証エラー"), "409": resp("コミュニティ名重複"), "422": resp("コミュニティ数上限") } },
                "get": { "tags": ["Communities"], "summary": "コミュニティ一覧を取得する",
                    "description": "?member=me で自分が所属するコミュニティのみ取得（認証必要）。",
                    "parameters": list_communities_params,
                    "responses": { "200": ok_json("取得成功", "ListCommunitiesResponse"), "401": resp("認証エラー") } }
            },
            "/communities/{id}": { "get": { "tags": ["Communities"], "summary": "コミュニティを取得する",
                "parameters": [id_param("id")],
                "responses": { "200": ok_json("取得成功", "CommunityResponse"), "404": resp("見つからない") } } }
    })
}

/// Members
fn member_paths() -> Value {
    let bearer = json!([{ "BearerAuth": [] }]);
    json!({
                "/communities/{id}/members": {
                "post": { "tags": ["Members"], "summary": "コミュニティに参加する", "security": bearer, "parameters": [id_param("id")],
                    "responses": { "201": ok_json("参加成功", "MemberResponse"), "401": resp("認証エラー"), "404": resp("見つからない"), "409": resp("参加済み") } },
                "get": { "tags": ["Members"], "summary": "メンバー一覧を取得する",
                    "description": "既定は ACTIVE メンバーのみ。閲覧者が ACTIVE な OWNER / ADMIN のときは承認待ち（PENDING）も先頭に含め、total もそれを数える。",
                    "parameters": [id_param("id"), page_params()[0].clone(), page_params()[1].clone()],
                    "responses": { "200": ok_json("取得成功", "MemberListResponse"), "404": resp("見つからない") } }
            },
            "/communities/{id}/members/me": { "delete": { "tags": ["Members"], "summary": "コミュニティを脱退する", "security": bearer,
                "parameters": [id_param("id")],
                "responses": { "200": { "description": "脱退成功" }, "401": resp("認証エラー"), "404": resp("見つからない"), "422": resp("オーナーは脱退不可") } } },
            "/communities/{id}/members/{memberId}": { "delete": { "tags": ["Members"], "summary": "メンバーID指定で脱退する", "security": bearer,
                "parameters": [id_param("id"), id_param("memberId")],
                "responses": { "200": { "description": "脱退成功" }, "401": resp("認証エラー"), "404": resp("見つからない"), "422": resp("オーナーは脱退不可") } } },
            "/communities/{id}/members/{memberId}/approve": { "patch": { "tags": ["Members"], "summary": "メンバーを承認する", "security": bearer,
                "parameters": [id_param("id"), id_param("memberId")],
                "responses": { "200": ok_json("承認成功", "MemberResponse"), "401": resp("認証エラー"), "403": resp("権限なし"),
                    "404": resp("見つからない"), "422": resp("既にアクティブ") } } },
            "/communities/{id}/members/{memberId}/reject": { "patch": { "tags": ["Members"], "summary": "参加申請を拒否する（承認待ちのメンバーのみ）", "security": bearer,
                "parameters": [id_param("id"), id_param("memberId")],
                "responses": { "204": { "description": "拒否成功" }, "401": resp("認証エラー"), "403": resp("権限なし"), "404": resp("見つからない"), "422": resp("オーナー、または承認待ちでないメンバー") } } }
    })
}

/// Events
fn event_paths() -> Value {
    let bearer = json!([{ "BearerAuth": [] }]);
    json!({
                "/communities/{id}/events": {
                "post": { "tags": ["Events"], "summary": "イベントを作成する（DRAFT）", "security": bearer, "parameters": [id_param("id")],
                    "requestBody": json_body("CreateEventRequest"),
                    "responses": { "201": ok_json("作成成功", "EventResponse"), "400": resp("バリデーションエラー"), "415": resp("Content-Type が application/json でない"), "411": resp("Content-Length がない（chunked）"), "413": resp("ボディが 100KB を超える"), "401": resp("認証エラー"),
                        "403": resp("権限なし"), "404": resp("見つからない"), "422": resp("日時不正") } },
                "get": { "tags": ["Events"], "summary": "コミュニティのイベント一覧を取得する",
                    "parameters": [id_param("id"), page_params()[0].clone(), page_params()[1].clone()],
                    "responses": { "200": ok_json("取得成功", "ListCommunityEventsResponse") } }
            }
    })
}

pub const SWAGGER_UI_HTML: &str = r##"<!doctype html>
<html lang="ja">
  <head>
    <meta charset="utf-8" />
    <title>Meetup API Docs</title>
    <link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5.17.14/swagger-ui.css"
      integrity="sha384-wxLW6kwyHktdDGr6Pv1zgm/VGJh99lfUbzSn6HNHBENZlCN7W602k9VkGdxuFvPn" crossorigin="anonymous" />
  </head>
  <body>
    <div id="swagger-ui"></div>
    <script src="https://cdn.jsdelivr.net/npm/swagger-ui-dist@5.17.14/swagger-ui-bundle.js"
      integrity="sha384-wmyclcVGX/WhUkdkATwhaK1X1JtiNrr2EoYJ+diV3vj4v6OC5yCeSu+yW13SYJep" crossorigin="anonymous"></script>
    <script>
      window.ui = SwaggerUIBundle({ url: "/openapi.json", dom_id: "#swagger-ui" });
    </script>
  </body>
</html>
"##;
