Feature: Unarchive a project
  Project administrators unarchive a project to work on it again.
  A project of an archived organization stays archived until its organization is unarchived.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the public project "Rocket"
    And Bob is a member of the project "Rocket" with the permission write
    And the project "Rocket" is archived

  Scenario: An administrator unarchives the project
    Given I am signed in as Alice
    When I want to unarchive the project with:
      | project | Rocket |
    And I want to show the project with:
      | project slug | rocket |
    Then the answer contains:
      | title    | Rocket |
      | archived | no     |

  Scenario: An unarchived project can be changed again
    Given I am signed in as Alice
    When I want to unarchive the project with:
      | project | Rocket |
    And Bob wants to create a folder with:
      | parent folder | root of Rocket |
      | name          | Specs          |
    Then it succeeds

  Scenario: Only an archived project can be unarchived
    Given I am signed in as Alice
    When I want to unarchive the project with:
      | project | Rocket |
    And I want to unarchive the project with:
      | project | Rocket |
    Then it fails because the project is not archived

  Scenario: A project of an archived organization cannot be unarchived before its organization
    Given Alice created the organization "Acme"
    And Alice created the public project "Shuttle" in the organization "Acme"
    And the organization "Acme" is archived
    And I am signed in as Alice
    When I want to unarchive the project with:
      | project | Shuttle |
    Then it fails because the organization is archived

  Scenario: Members who do not administrate the project cannot unarchive it
    Given I am signed in as Bob
    When I want to unarchive the project with:
      | project | Rocket |
    Then it fails because I am not allowed to administrate the project

  Scenario: Administrators of the organization unarchive a project whose administrators are gone
    Given Dave is registered
    And Erin is registered
    And Erin created the organization "Acme"
    And Dave is a member of the organization "Acme" with the permission project create
    And Dave created the private project "Launchpad" in the organization "Acme"
    And the project "Launchpad" is archived
    And I am signed in as Dave
    When I want to close my account
    And Erin wants to unarchive the project with:
      | project | Launchpad |
    And Erin wants to show the project with:
      | project slug      | launchpad |
      | organization slug | acme      |
    Then the answer contains:
      | title       | Launchpad |
      | archived    | no        |
      | permissions | admin     |
