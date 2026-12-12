Feature: Rename an organization
  Organization administrators rename their organization, which changes its slug.
  Two organizations cannot have the same name.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Alice created the organization "Globex"
    And Bob is a member of the organization "Acme" with the permissions project create and project write

  Scenario: An administrator renames the organization
    Given I am signed in as Alice
    When I want to rename the organization with:
      | organization | Acme              |
      | name         | Acme Incorporated |
    Then the answer contains:
      | name | Acme Incorporated |
      | slug | acme-incorporated |

  Scenario: The organization is found by its new slug
    Given I am signed in as Alice
    When I want to rename the organization with:
      | organization | Acme              |
      | name         | Acme Incorporated |
    And I want to show the organization with:
      | organization slug | acme-incorporated |
    Then the answer contains:
      | name | Acme Incorporated |

  Scenario: Keeping the same name
    Given I am signed in as Alice
    When I want to rename the organization with:
      | organization | Acme |
      | name         | Acme |
    Then it succeeds

  Scenario: Another organization has this name
    Given I am signed in as Alice
    When I want to rename the organization with:
      | organization | Acme   |
      | name         | Globex |
    Then it fails because the organization already exists

  Scenario: Members who do not administrate the organization cannot rename it
    Given I am signed in as Bob
    When I want to rename the organization with:
      | organization | Acme      |
      | name         | Bob's Org |
    Then it fails because I am not allowed to administrate the organization

  Scenario: Archived organizations cannot be changed
    Given the organization "Acme" is archived
    And I am signed in as Alice
    When I want to rename the organization with:
      | organization | Acme              |
      | name         | Acme Incorporated |
    Then it fails because the organization is archived
