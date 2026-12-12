Feature: Remove a user from an organization
  Organization administrators remove members from their organization.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme" with the permission project write

  Scenario: An administrator removes a member
    Given I am signed in as Alice
    When I want to remove a user from the organization with:
      | organization | Acme |
      | user         | Bob  |
    And I want to list the organization members with:
      | organization | Acme |
    Then the answer lists:
      | user  |
      | Alice |

  Scenario: The user is not a member
    Given I am signed in as Alice
    When I want to remove a user from the organization with:
      | organization | Acme    |
      | user         | Charlie |
    Then it fails because the user is not part of the organization

  Scenario: Members who do not administrate the organization cannot remove anyone
    Given I am signed in as Bob
    When I want to remove a user from the organization with:
      | organization | Acme  |
      | user         | Alice |
    Then it fails because I am not allowed to administrate the organization

  Scenario: The last administrator cannot be removed
    Given I am signed in as Alice
    When I want to remove a user from the organization with:
      | organization | Acme  |
      | user         | Alice |
    Then it fails because the organization needs an administrator

  Scenario: An administrator is removed once another member administrates the organization
    Given Charlie is a member of the organization "Acme" with the permission admin
    And I am signed in as Charlie
    When I want to remove a user from the organization with:
      | organization | Acme  |
      | user         | Alice |
    Then it succeeds

  Scenario: Archived organizations cannot be changed
    Given the organization "Acme" is archived
    And I am signed in as Alice
    When I want to remove a user from the organization with:
      | organization | Acme |
      | user         | Bob  |
    Then it fails because the organization is archived
