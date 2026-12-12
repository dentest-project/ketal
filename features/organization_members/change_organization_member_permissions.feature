Feature: Change the permissions of an organization member
  Organization administrators decide what each member may do: administrate the organization,
  create projects in it, write in its projects or only read.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme"

  Scenario: An administrator gives permissions to a member
    Given I am signed in as Alice
    When I want to change the organization member permissions with:
      | organization | Acme                          |
      | user         | Bob                           |
      | permissions  | project create, project write |
    Then the answer contains:
      | user        | Bob                           |
      | permissions | project create, project write |

  Scenario: A member promoted administrator can administrate the organization
    Given I am signed in as Alice
    When I want to change the organization member permissions with:
      | organization | Acme  |
      | user         | Bob   |
      | permissions  | admin |
    And Bob wants to rename the organization with:
      | organization | Acme      |
      | name         | Acme Corp |
    Then it succeeds

  Scenario: Only members can have permissions
    Given I am signed in as Alice
    When I want to change the organization member permissions with:
      | organization | Acme    |
      | user         | Charlie |
      | permissions  | read    |
    Then it fails because the user is not part of the organization

  Scenario: Members who do not administrate the organization cannot change permissions
    Given I am signed in as Bob
    When I want to change the organization member permissions with:
      | organization | Acme  |
      | user         | Bob   |
      | permissions  | admin |
    Then it fails because I am not allowed to administrate the organization

  Scenario: The last administrator cannot give up administrating the organization
    Given I am signed in as Alice
    When I want to change the organization member permissions with:
      | organization | Acme          |
      | user         | Alice         |
      | permissions  | project write |
    Then it fails because the organization needs an administrator

  Scenario: An administrator gives up administrating the organization once another member administrates it
    Given I am signed in as Alice
    When I want to change the organization member permissions with:
      | organization | Acme  |
      | user         | Bob   |
      | permissions  | admin |
    And I want to change the organization member permissions with:
      | organization | Acme          |
      | user         | Alice         |
      | permissions  | project write |
    Then it succeeds

  Scenario: Archived organizations cannot be changed
    Given the organization "Acme" is archived
    And I am signed in as Alice
    When I want to change the organization member permissions with:
      | organization | Acme                          |
      | user         | Bob                           |
      | permissions  | project create, project write |
    Then it fails because the organization is archived
