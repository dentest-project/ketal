Feature: Configure an issue tracker of an organization
  Organization administrators connect their organization to an issue tracker.
  An organization is connected at most once to each issue tracker.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Alice created the organization "Globex"
    And Bob is a member of the organization "Acme" with the permission project write
    And the organization "Globex" uses these issue trackers:
      | issue tracker | api url                    | user identifier    | access token |
      | jira          | https://globex.example.com | bot@globex.example | old secret   |
    And I am signed in as Alice

  Scenario: Connecting an organization to an issue tracker
    When I want to configure an organization issue tracker with:
      | organization    | Acme                     |
      | issue tracker   | jira                     |
      | api url         | https://acme.example.com |
      | user identifier | bot@acme.example         |
      | access token    | secret                   |
    Then the answer contains:
      | issue tracker   | jira                     |
      | api url         | https://acme.example.com |
      | user identifier | bot@acme.example         |

  Scenario: The user identifier is optional
    When I want to configure an organization issue tracker with:
      | organization    | Acme                     |
      | issue tracker   | jira                     |
      | api url         | https://acme.example.com |
      | user identifier | nothing                  |
      | access token    | secret                   |
    Then it succeeds

  Scenario: Configuring an issue tracker again replaces its connection
    When I want to configure an organization issue tracker with:
      | organization    | Globex                         |
      | issue tracker   | jira                           |
      | api url         | https://new-globex.example.com |
      | user identifier | admin@globex.example           |
      | access token    | new secret                     |
    And I want to list the organization issue trackers with:
      | organization | Globex |
    Then the answer lists:
      | issue tracker | api url                        | user identifier      | access token |
      | jira          | https://new-globex.example.com | admin@globex.example | new secret   |

  Scenario: Members who do not administrate the organization cannot configure issue trackers
    Given I am signed in as Bob
    When I want to configure an organization issue tracker with:
      | organization    | Acme                     |
      | issue tracker   | jira                     |
      | api url         | https://acme.example.com |
      | user identifier | bot@acme.example         |
      | access token    | secret                   |
    Then it fails because I am not allowed to administrate the organization

  Scenario: Archived organizations cannot be changed
    Given the organization "Acme" is archived
    When I want to configure an organization issue tracker with:
      | organization    | Acme                     |
      | issue tracker   | jira                     |
      | api url         | https://acme.example.com |
      | user identifier | bot@acme.example         |
      | access token    | secret                   |
    Then it fails because the organization is archived
