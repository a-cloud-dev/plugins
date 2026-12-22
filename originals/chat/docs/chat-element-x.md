Element X sign-in (reading of matrix-sdk 0.20.0, ruma-client-api 0.26.0, element-x-ios/android develop)
- Password works only as fallback: OAuth wins if GET /_matrix/client/v1/auth_metadata answers and parses. (ios AuthenticationService.swift l.86-91, android LoginModePresenter.kt l.90-98, ffi client.rs homeserver_login_details)
- /versions must have unstable_features org.matrix.simplified_msc3575=true (sdk sliding_sync/client.rs).
- auth_metadata required: issuer, authorization_endpoint, token_endpoint, response_types_supported, response_modes_supported, grant_types_supported, revocation_endpoint, code_challenge_methods_supported; https URLs required (ruma get_authorization_server_metadata.rs l.199-235).
- Registration: POST registration_endpoint JSON application_type native, token_endpoint_auth_method none, grant_types authorization_code+refresh_token(+device_code), response_types code, redirect_uris [one], client_uri, localized client_name/logo_uri/policy_uri/tos_uri (sdk registration.rs l.240-290).
- Authorize: response_type=code, PKCE S256, state, scope "urn:matrix:client:api:*" + "urn:matrix:client:device:<ID>" (client generated id, oauth/mod.rs l.846-867); no response_mode, no nonce; prompt=consent (login) or create (register, only if prompt_values_supported has create); login_hint optional.
- Token: authorization_code with code_verifier+redirect_uri, public client; device id is not read from the response; /whoami afterwards.
- Refresh: grant_type=refresh_token; new refresh token optional (old kept); rotation tolerated.
- Logout: POST revocation_endpoint with the access token; should revoke both tokens.
- Account management: account_management_uri + ?action=org.matrix.profile|devices_list|device_view|device_delete (+device_id).
