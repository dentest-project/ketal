Feature: Remove an issue tracker from an organization
  Organization administrators disconnect their organization from an issue tracker.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Alice created the organization "Globex"
    And Bob is a member of the organization "Acme" with the permission project write
    And the organization "Acme" uses these issue trackers:
      | issue tracker | api url                  | user identifier  | access token |
      | jira          | https://acme.example.com | bot@acme.example | secret       |

  Scenario: An administrator removes an issue tracker
    Given I am signed in as Alice
    When I want to remove an organization issue tracker with:
      | organization  | Acme |
      | issue tracker | jira |
    And I want to list the organization issue trackers with:
      | organization | Acme |
    Then the answer lists nothing

  Scenario: The organization does not use this issue tracker
    Given I am signed in as Alice
    When I want to remove an organization issue tracker with:
      | organization  | Globex |
      | issue tracker | jira   |
    Then it fails because the issue tracker configuration does not exist

  Scenario: Members who do not administrate the organization cannot remove issue trackers
    Given I am signed in as Bob
    When I want to remove an organization issue tracker with:
      | organization  | Acme |
      | issue tracker | jira |
    Then it fails because I am not allowed to administrate the organization

  Scenario: Archived organizations cannot be changed
    Given the organization "Acme" is archived
    And I am signed in as Alice
    When I want to remove an organization issue tracker with:
      | organization  | Acme |
      | issue tracker | jira |
    Then it fails because the organization is archived
