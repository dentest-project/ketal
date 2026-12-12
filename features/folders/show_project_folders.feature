Feature: Show the folders of a project
  People allowed to read a project see all of its folders, from its root folder.

  Background:
    Given these people are registered:
      | username |
      | Alice    |
      | Bob      |
    And Alice created the private project "Rocket"
    And "root of Rocket" contains the folder "Specs"
    And "root of Rocket" contains the folder "Archive"
    And "Specs" contains the folder "Billing"

  Scenario: A member sees the folders
    Given I am signed in as Alice
    When I want to show the project folders with:
      | project | Rocket |
    Then the answer contains:
      | project                   | Rocket         |
      | root folder               | /              |
      | root folder's sub folders | Archive, Specs |

  Scenario: People not allowed to read the project cannot see its folders
    Given I am signed in as Bob
    When I want to show the project folders with:
      | project | Rocket |
    Then it fails because I am not allowed to read the project

  Scenario: Someone who is not signed in sees the folders of a public project
    Given Alice created the public project "Open Rocket"
    And "root of Open Rocket" contains the folder "Docs"
    And I am not signed in
    When I want to show the project folders with:
      | project | Open Rocket |
    Then the answer contains:
      | root folder's sub folders | Docs |

  Scenario: Someone who is not signed in cannot see the folders of a private project
    Given I am not signed in
    When I want to show the project folders with:
      | project | Rocket |
    Then it fails because I am not allowed to read the project
