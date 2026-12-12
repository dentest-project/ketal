Feature: Add a user to an organization
  Organization administrators add people to their organization, without any permission at first.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
      | Charlie  |
    And Alice created the organization "Acme"
    And Charlie is a member of the organization "Acme" with the permissions project create and project write

  Scenario: An administrator adds someone
    Given I am signed in as Alice
    When I want to add a user to the organization with:
      | organization | Acme |
      | user         | Bob  |
    Then the answer contains:
      | organization | Acme    |
      | user         | Bob     |
      | permissions  | nothing |

  Scenario: The new member sees the organization
    Given I am signed in as Alice
    When I want to add a user to the organization with:
      | organization | Acme |
      | user         | Bob  |
    And I sign in as Bob
    And I want to list my organizations
    Then the answer lists:
      | name |
      | Acme |

  Scenario: The user is already a member
    Given I am signed in as Alice
    When I want to add a user to the organization with:
      | organization | Acme    |
      | user         | Charlie |
    Then it fails because the user is already part of the organization

  Scenario: Members who do not administrate the organization cannot add anyone
    Given I am signed in as Charlie
    When I want to add a user to the organization with:
      | organization | Acme |
      | user         | Bob  |
    Then it fails because I am not allowed to administrate the organization

  Scenario: People outside of the organization cannot add anyone
    Given I am signed in as Bob
    When I want to add a user to the organization with:
      | organization | Acme |
      | user         | Bob  |
    Then it fails because I am not allowed to administrate the organization

  Scenario: Someone who is not signed in
    Given I am not signed in
    When I want to add a user to the organization with:
      | organization | Acme |
      | user         | Bob  |
    Then I am denied access

  Scenario: Archived organizations cannot be changed
    Given the organization "Acme" is archived
    And I am signed in as Alice
    When I want to add a user to the organization with:
      | organization | Acme |
      | user         | Bob  |
    Then it fails because the organization is archived
