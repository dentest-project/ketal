Feature: Archive an organization
  Organization administrators archive an organization they no longer use.
  An archived organization and its projects can still be read, but they can no longer be changed.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme" with the permission project write
    And Alice created the public project "Rocket" in the organization "Acme"

  Scenario: An administrator archives the organization
    Given I am signed in as Alice
    When I want to archive the organization with:
      | organization | Acme |
    And I want to show the organization with:
      | organization slug | acme |
    Then the answer contains:
      | name     | Acme |
      | archived | yes  |

  Scenario: The projects of an archived organization can still be read
    Given I am signed in as Alice
    When I want to archive the organization with:
      | organization | Acme |
    And I want to show the project with:
      | project slug      | rocket |
      | organization slug | acme   |
    Then the answer contains:
      | title    | Rocket |
      | archived | yes    |

  Scenario: The projects of an archived organization can no longer be changed
    Given I am signed in as Alice
    When I want to archive the organization with:
      | organization | Acme |
    And Bob wants to create a folder with:
      | parent folder | root of Rocket |
      | name          | Specs          |
    Then it fails because the project is archived

  Scenario: An organization is archived only once
    Given the organization "Acme" is archived
    And I am signed in as Alice
    When I want to archive the organization with:
      | organization | Acme |
    Then it fails because the organization is archived

  Scenario: Members who do not administrate the organization cannot archive it
    Given I am signed in as Bob
    When I want to archive the organization with:
      | organization | Acme |
    Then it fails because I am not allowed to administrate the organization
