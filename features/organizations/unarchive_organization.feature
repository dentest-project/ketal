Feature: Unarchive an organization
  Organization administrators unarchive an organization to work in it again.
  Its projects can be changed again, except the ones that were archived on their own.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the organization "Acme"
    And Bob is a member of the organization "Acme" with the permission project write
    And Alice created the public project "Rocket" in the organization "Acme"
    And Alice created the public project "Shuttle" in the organization "Acme"
    And the project "Shuttle" is archived
    And the organization "Acme" is archived

  Scenario: An administrator unarchives the organization
    Given I am signed in as Alice
    When I want to unarchive the organization with:
      | organization | Acme |
    And I want to show the organization with:
      | organization slug | acme |
    Then the answer contains:
      | name     | Acme |
      | archived | no   |

  Scenario: The projects of an unarchived organization can be changed again
    Given I am signed in as Alice
    When I want to unarchive the organization with:
      | organization | Acme |
    And Bob wants to create a folder with:
      | parent folder | root of Rocket |
      | name          | Specs          |
    Then it succeeds

  Scenario: The projects archived on their own stay archived
    Given I am signed in as Alice
    When I want to unarchive the organization with:
      | organization | Acme |
    And I want to list the organization projects with:
      | organization | Acme |
    Then the answer lists:
      | title   | archived |
      | Rocket  | no       |
      | Shuttle | yes      |

  Scenario: Only an archived organization can be unarchived
    Given I am signed in as Alice
    When I want to unarchive the organization with:
      | organization | Acme |
    And I want to unarchive the organization with:
      | organization | Acme |
    Then it fails because the organization is not archived

  Scenario: Members who do not administrate the organization cannot unarchive it
    Given I am signed in as Bob
    When I want to unarchive the organization with:
      | organization | Acme |
    Then it fails because I am not allowed to administrate the organization
